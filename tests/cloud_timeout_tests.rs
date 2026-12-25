//! Cloud operations must end when the server stops answering (#862).
//!
//! Git's time limits are global, so these tests have their own process, where
//! short limits can't disturb other tests.

use quest::history::cloud::{self, CloudConfig, REMOTE_NAME};
use quest::history::HistoryRepo;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{mpsc, Arc, Once};
use std::time::Duration;

const LIMIT: Duration = Duration::from_secs(1);

/// A folder with one snapshot. Every test needs one before it uses git, so this
/// also sets the limits.
fn save_folder() -> tempfile::TempDir {
    static LIMITS: Once = Once::new();
    // SAFETY: every test waits here before it starts a cloud operation.
    LIMITS.call_once(|| unsafe { cloud::set_git_timeouts(LIMIT, LIMIT) });

    let dir = tempfile::tempdir().unwrap();
    let vault = HistoryRepo::init(dir.path()).unwrap();
    std::fs::write(dir.path().join("hero.json"), "{}").unwrap();
    vault.commit_raw("snapshot").unwrap();
    dir
}

/// Start a server that calls `answer` for each connection and never hangs up
/// by itself. Returns its address.
fn server(answer: impl Fn(&mut TcpStream) + Send + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    std::thread::spawn(move || {
        let mut open = Vec::new();
        for mut connection in listener.incoming().flatten() {
            answer(&mut connection);
            open.push(connection);
        }
    });
    address
}

/// Read one request without a body.
fn read_request(connection: &mut TcpStream) {
    let mut request = Vec::new();
    let mut byte = [0];
    while !request.ends_with(b"\r\n\r\n") && connection.read(&mut byte).unwrap_or(0) == 1 {
        request.push(byte[0]);
    }
}

fn config(url: &str) -> CloudConfig {
    CloudConfig {
        token: "token".to_string(),
        username: "user".to_string(),
        repo_url: url.to_string(),
    }
}

fn set_remote(dir: &Path, url: &str) {
    let git = git2::Repository::open(dir).unwrap();
    if git.find_remote(REMOTE_NAME).is_ok() {
        git.remote_set_url(REMOTE_NAME, url).unwrap();
    } else {
        git.remote(REMOTE_NAME, url).unwrap();
    }
}

/// Run a cloud operation on `dir`. Fails the test, instead of hanging it, if
/// the operation doesn't end.
fn run(
    dir: &Path,
    operation: impl FnOnce(&Path) -> Result<(), String> + Send + 'static,
) -> Result<(), String> {
    let (tx, rx) = mpsc::channel();
    let dir = dir.to_path_buf();
    std::thread::spawn(move || tx.send(operation(&dir)));
    rx.recv_timeout(LIMIT * 20)
        .expect("the operation should end")
}

fn assert_timed_out(result: Result<(), String>) {
    let error = result.expect_err("nothing answered");
    assert_eq!(
        cloud::sanitize_cloud_error(&error),
        "GitHub timed out — try again",
        "{error}"
    );
}

type Operation = fn(&Path) -> Result<(), String>;

/// The player gets an error, and can upload again without a restart.
#[test]
fn a_server_that_never_answers_ends_every_operation() {
    let silent = server(|_| {});
    let operations: [Operation; 3] = [
        |dir| cloud::fetch_all(dir, "token"),
        |dir| cloud::push_all_branches(dir, "token", &mut vec![]),
        |dir| cloud::keep_local(dir, "main", "token").map(|_| ()),
    ];
    std::thread::scope(|scope| {
        for scheme in ["http", "https"] {
            for operation in operations {
                let url = format!("{scheme}://{silent}/saves.git");
                scope.spawn(move || {
                    let dir = save_folder();
                    set_remote(dir.path(), &url);
                    assert_timed_out(run(dir.path(), operation));

                    let working = tempfile::tempdir().unwrap();
                    let working_repo = git2::Repository::init_bare(working.path()).unwrap();
                    set_remote(dir.path(), working.path().to_str().unwrap());
                    let push = |dir: &Path| cloud::push_all_branches(dir, "token", &mut vec![]);
                    assert_eq!(run(dir.path(), push), Ok(()));
                    assert!(working_repo.refname_to_id("refs/heads/main").is_ok());
                });
            }
        }
    });
}

#[test]
fn a_restore_that_gets_no_answer_can_be_tried_again() {
    let dir = save_folder();
    let silent = config(&format!("http://{}/saves.git", server(|_| {})));
    let restore = |config| move |dir: &Path| cloud::link_and_fetch(dir, &config);
    assert_timed_out(run(dir.path(), restore(silent)));
    assert!(cloud::load_config(dir.path()).is_none());

    let working = tempfile::tempdir().unwrap();
    git2::Repository::init_bare(working.path()).unwrap();
    let working = config(working.path().to_str().unwrap());
    assert_eq!(run(dir.path(), restore(working)), Ok(()));
    assert!(cloud::load_config(dir.path()).is_some());
}

/// What a git server answers for a repository without any saves.
const EMPTY_REPOSITORY: &str = "HTTP/1.1 200 OK\r\n\
    Content-Type: application/x-git-upload-pack-advertisement\r\n\
    Content-Length: 38\r\n\r\n\
    001e# service=git-upload-pack\n00000000";

#[test]
fn a_server_that_stops_in_the_middle_of_an_answer_ends_the_download() {
    let dir = save_folder();
    let stalled = server(|connection| {
        read_request(connection);
        let half = &EMPTY_REPOSITORY.as_bytes()[..EMPTY_REPOSITORY.len() - 20];
        let _ = connection.write_all(half);
    });
    set_remote(dir.path(), &format!("http://{stalled}/saves.git"));
    let fetch = |dir: &Path| cloud::fetch_all(dir, "token");
    assert_timed_out(run(dir.path(), fetch));
}

/// The answer takes twice as long as the limit, but data keeps coming.
#[test]
fn a_slow_connection_is_not_cut_off() {
    let dir = save_folder();
    let slow = server(|connection| {
        read_request(connection);
        for part in EMPTY_REPOSITORY
            .as_bytes()
            .chunks(EMPTY_REPOSITORY.len() / 8 + 1)
        {
            std::thread::sleep(LIMIT / 4);
            let _ = connection.write_all(part);
        }
    });
    set_remote(dir.path(), &format!("http://{slow}/saves.git"));
    let fetch = |dir: &Path| cloud::fetch_all(dir, "token");
    assert_eq!(run(dir.path(), fetch), Ok(()));
}

/// Git asks for credentials again after every rejection.
#[test]
fn a_rejected_token_is_not_sent_again_and_again() {
    let dir = save_folder();
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    let rejecting = server(move |connection| {
        read_request(connection);
        counter.fetch_add(1, Ordering::SeqCst);
        let _ = connection.write_all(
            b"HTTP/1.1 401 Unauthorized\r\nWWW-Authenticate: Basic realm=\"GitHub\"\r\n\
              Connection: close\r\nContent-Length: 0\r\n\r\n",
        );
    });
    // The game puts the token in the address too.
    let url = format!("http://x-access-token:token@{rejecting}/saves.git");
    set_remote(dir.path(), &url);
    let error = run(dir.path(), |dir| cloud::fetch_all(dir, "token")).unwrap_err();
    assert!(cloud::is_auth_error(&error), "{error}");
    let shown = cloud::sanitize_cloud_error(&error);
    assert!(shown.contains("rejected the token"), "{shown}");
    // Once without the token, once from the address, once from the callback.
    assert_eq!(requests.load(Ordering::SeqCst), 3);
}

#[test]
fn an_outage_of_the_git_server_is_explained() {
    let dir = save_folder();
    let broken = server(|connection| {
        read_request(connection);
        let _ =
            connection.write_all(b"HTTP/1.1 503 Service Unavailable\r\nContent-Length: 0\r\n\r\n");
    });
    set_remote(dir.path(), &format!("http://{broken}/saves.git"));
    let error = run(dir.path(), |dir| cloud::fetch_all(dir, "token")).unwrap_err();
    let shown = cloud::sanitize_cloud_error(&error);
    assert!(shown.contains("temporarily unavailable"), "{error}");
}
