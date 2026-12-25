//! What happens to the timelines when GitHub refuses an upload (#881).
//!
//! A server on this computer speaks as much of git's upload protocol as is
//! needed to refuse one the way GitHub does.

use git2::{Oid, Repository};
use quest::history::cloud::{self, REMOTE_NAME};
use quest::history::HistoryRepo;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Why an upload is refused: the status of the branch, and the text that git
/// prints after "remote:".
struct Refusal {
    status: &'static str,
    text: &'static str,
}

const RULES: &str = "push declined due to repository rule violations";

const SECRET: Refusal = Refusal {
    status: RULES,
    text: "error: GH013: Repository rule violations found for refs/heads/main.\n\n\
           - GITHUB PUSH PROTECTION\n\
           Resolve the following violations before pushing again\n\n\
           - Push cannot contain secrets\n\n\
           GitHub Personal Access Token\n locations:\n - commit: 1\n path: .cloud.json:2\n",
};

/// Looks at the repository, which has the uploaded snapshot, but not on a
/// branch yet.
type Check = dyn Fn(&Repository, Oid) -> Option<Refusal> + Send;

/// A cloud that calls `check` for every uploaded branch.
fn cloud_that(check: impl Fn(&Repository, Oid) -> Option<Refusal> + Send + 'static) -> Cloud {
    let dir = tempfile::tempdir().unwrap();
    Repository::init_bare(dir.path()).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/saves.git", listener.local_addr().unwrap());
    let path = dir.path().to_path_buf();
    let uploads = Arc::new(Mutex::new(0));
    let count = uploads.clone();
    std::thread::spawn(move || {
        let check: Box<Check> = Box::new(check);
        for connection in listener.incoming().flatten() {
            serve(connection, &path, &check, &count);
        }
    });
    Cloud { dir, url, uploads }
}

struct Cloud {
    dir: tempfile::TempDir,
    url: String,
    uploads: Arc<Mutex<u32>>,
}

/// Answer the requests on one connection until git closes it.
fn serve(mut connection: TcpStream, path: &Path, check: &Check, uploads: &Mutex<u32>) {
    let repo = Repository::open(path).unwrap();
    let mut reader = BufReader::new(connection.try_clone().unwrap());
    while let Some((line, body)) = read_request(&mut reader) {
        let (kind, answer) = if line.starts_with("GET ") {
            ("advertisement", advertise(&repo))
        } else {
            *uploads.lock().unwrap() += 1;
            ("result", receive(&repo, &body, check))
        };
        let head = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/x-git-receive-pack-{kind}\r\n\
             Content-Length: {}\r\n\r\n",
            answer.len()
        );
        connection.write_all(head.as_bytes()).unwrap();
        connection.write_all(&answer).unwrap();
    }
}

fn read_request(reader: &mut impl BufRead) -> Option<(String, Vec<u8>)> {
    let mut line = String::new();
    let mut length = Some(0);
    let mut first = None;
    loop {
        line.clear();
        if reader.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let header = line.trim_end().to_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("content-length: ") {
            length = Some(value.parse().unwrap());
        } else if header == "transfer-encoding: chunked" {
            length = None;
        }
        first.get_or_insert(line.clone());
    }
    let mut body = Vec::new();
    match length {
        Some(length) => {
            reader.take(length).read_to_end(&mut body).ok()?;
        }
        None => loop {
            line.clear();
            reader.read_line(&mut line).ok()?;
            let size = u64::from_str_radix(line.trim(), 16).unwrap();
            reader.take(size).read_to_end(&mut body).ok()?;
            reader.read_line(&mut line).ok()?;
            if size == 0 {
                break;
            }
        },
    }
    Some((first?, body))
}

fn packet(data: &[u8]) -> Vec<u8> {
    let mut packet = format!("{:04x}", data.len() + 4).into_bytes();
    packet.extend_from_slice(data);
    packet
}

fn advertise(repo: &Repository) -> Vec<u8> {
    let mut refs: Vec<String> = Vec::new();
    for reference in repo.references().unwrap().flatten() {
        refs.push(format!(
            "{} {}",
            reference.target().unwrap(),
            reference.name().unwrap()
        ));
    }
    if refs.is_empty() {
        refs.push(format!("{} capabilities^{{}}", "0".repeat(40)));
    }
    refs[0] += "\0report-status side-band-64k ofs-delta";
    let mut answer = packet(b"# service=git-receive-pack\n");
    answer.extend_from_slice(b"0000");
    for line in refs {
        answer.extend(packet(format!("{line}\n").as_bytes()));
    }
    answer.extend_from_slice(b"0000");
    answer
}

fn receive(repo: &Repository, body: &[u8], check: &Check) -> Vec<u8> {
    let length = std::str::from_utf8(&body[..4]).unwrap();
    let length = usize::from_str_radix(length, 16).unwrap();
    let command = std::str::from_utf8(&body[4..length]).unwrap();
    let command = command.split('\0').next().unwrap();
    let [_, new, branch] = command.split(' ').collect::<Vec<_>>()[..] else {
        panic!("{command}");
    };
    assert_eq!(&body[length..length + 4], b"0000", "one branch at a time");
    let odb = repo.odb().unwrap();
    let mut pack = odb.packwriter().unwrap();
    pack.write_all(&body[length + 4..]).unwrap();
    pack.commit().unwrap();

    let new = Oid::from_str(new).unwrap();
    let refusal = check(repo, new);
    let mut answer = Vec::new();
    let status = match &refusal {
        Some(refusal) => {
            answer.extend(packet(format!("\x02{}", refusal.text).as_bytes()));
            format!("ng {branch} {}\n", refusal.status)
        }
        None => {
            repo.reference(branch, new, true, "upload").unwrap();
            format!("ok {branch}\n")
        }
    };
    let mut report = vec![1];
    report.extend(packet(b"unpack ok\n"));
    report.extend(packet(status.as_bytes()));
    report.extend_from_slice(b"0000");
    answer.extend(packet(&report));
    answer.extend_from_slice(b"0000");
    answer
}

/// What GitHub's push protection does: look for a token in every new snapshot.
fn finds_token(repo: &Repository, new: Oid) -> bool {
    let mut walk = repo.revwalk().unwrap();
    walk.push(new).unwrap();
    walk.flatten().any(|oid| {
        let tree = repo.find_commit(oid).unwrap().tree().unwrap();
        let mut found = false;
        tree.walk(git2::TreeWalkMode::PreOrder, |_, entry| {
            found |= entry.name() == Ok(".cloud.json");
            git2::TreeWalkResult::Ok
        })
        .unwrap();
        found
    })
}

fn protected(repo: &Repository, new: Oid) -> Option<Refusal> {
    finds_token(repo, new).then_some(SECRET)
}

/// The saves of a player.
struct Vault {
    dir: tempfile::TempDir,
    repo: HistoryRepo,
}

impl Vault {
    fn new(cloud: &Cloud) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let repo = HistoryRepo::init(dir.path()).unwrap();
        let vault = Self { dir, repo };
        vault.git().remote(REMOTE_NAME, &cloud.url).unwrap();
        vault.play("one");
        vault.play("two");
        vault
    }

    /// The first versions of the cloud put the token into the snapshots.
    fn with_leaked_token(cloud: &Cloud, file: &str) -> Self {
        let vault = Self::new(cloud);
        let path = vault.dir.path().join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(vault.dir.path().join(".gitignore"), "").unwrap();
        std::fs::write(&path, r#"{"token": "ghp_1"}"#).unwrap();
        vault.play("three");
        std::fs::remove_file(path).unwrap();
        std::fs::write(vault.dir.path().join(".gitignore"), ".cloud.json\n").unwrap();
        vault.play("four");
        vault
    }

    fn git(&self) -> Repository {
        Repository::open(self.dir.path()).unwrap()
    }

    fn play(&self, progress: &str) {
        std::fs::write(self.dir.path().join("hero.json"), progress).unwrap();
        let label = format!("{progress} | Lv18 P0 Z2-3 2h15m @Hero");
        self.repo.commit_raw(&label).unwrap();
    }

    fn tip(&self, branch: &str) -> Oid {
        let name = format!("refs/heads/{branch}");
        self.git().refname_to_id(&name).unwrap()
    }

    fn snapshots(&self, branch: &str) -> usize {
        self.repo.list_commits(branch).unwrap().len()
    }

    /// Returns the timelines that were replaced, too.
    fn upload(&self) -> (Result<(), String>, Vec<String>) {
        let mut replaced: Vec<String> = Vec::new();
        let result = cloud::push_all_branches(self.dir.path(), "token", &mut replaced);
        (result, replaced)
    }
}

/// The history used to be replaced for each of these.
#[test]
fn only_a_leaked_token_replaces_a_timeline() {
    let refusals: [fn() -> Refusal; 5] = [
        || Refusal {
            status: RULES,
            text: "error: GH013: Repository rule violations found for refs/heads/main.\n\n\
                   - Changes must be made through a pull request.\n",
        },
        // Nothing says why.
        || Refusal {
            status: RULES,
            text: "",
        },
        || Refusal {
            status: "push declined due to email privacy restrictions",
            text: "error: GH007: Your push would publish a private email address.\n",
        },
        || Refusal {
            status: "protected branch hook declined",
            text: "error: GH006: Protected branch update failed.\n",
        },
        // No snapshot holds the token, so replacing them would be no use.
        || SECRET,
    ];
    for refusal in refusals {
        let cloud = cloud_that(move |_, _| Some(refusal()));
        let vault = Vault::new(&cloud);
        let before = vault.tip("main");
        let (result, replaced) = vault.upload();
        let error = result.unwrap_err();
        let shown = cloud::sanitize_cloud_error(&error);
        let expected = refusal().status;
        assert!(shown.starts_with("GitHub refused the upload"), "{shown}");
        assert!(expected == RULES || shown.contains(expected), "{shown}");
        assert_eq!((vault.tip("main"), replaced.len()), (before, 0), "{error}");
        assert_eq!(vault.snapshots("main"), 3);
        assert_eq!(*cloud.uploads.lock().unwrap(), 1, "{error}");
    }
}

/// Another rule applies even though an old snapshot holds the token.
#[test]
fn a_leaked_token_is_no_reason_when_github_names_another() {
    let cloud = cloud_that(|_, _| {
        Some(Refusal {
            status: RULES,
            text: "- Changes must be made through a pull request.\n",
        })
    });
    let vault = Vault::with_leaked_token(&cloud, ".cloud.json");
    let before = vault.tip("main");
    let (result, replaced) = vault.upload();
    assert!(result.is_err() && replaced.is_empty());
    assert_eq!(vault.tip("main"), before);
}

#[test]
fn a_leaked_token_leaves_one_snapshot_of_the_newest_saves() {
    let cloud = cloud_that(protected);
    let vault = Vault::with_leaked_token(&cloud, ".cloud.json");
    let clean = vault.repo.list_commits("main").unwrap().pop().unwrap().id;
    let git = vault.git();
    let first = git.revparse_single(&clean).unwrap().id();
    git.branch("old", &git.find_commit(first).unwrap(), false)
        .unwrap();

    let (result, replaced) = vault.upload();
    assert_eq!((result, replaced), (Ok(()), vec!["main".to_string()]));
    let left = vault.repo.list_commits("main").unwrap();
    assert_eq!(left.len(), 1);
    assert_eq!((left[0].level, left[0].playtime), (18, 8100));
    assert!(left[0].message.contains("token"), "{}", left[0].message);
    let hero = std::fs::read_to_string(vault.dir.path().join("hero.json"));
    assert_eq!(hero.unwrap(), "four");
    let in_cloud = Repository::open(cloud.dir.path()).unwrap();
    let uploaded = |name: &str| in_cloud.refname_to_id(name).unwrap();
    assert_eq!(uploaded("refs/heads/main"), vault.tip("main"));
    assert_eq!(
        (uploaded("refs/heads/old"), vault.tip("old")),
        (first, first)
    );

    // From now on, uploads are normal ones.
    vault.play("five");
    assert_eq!(vault.upload(), (Ok(()), vec![]));
    assert_eq!(vault.snapshots("main"), 2);
}

/// `quest update` used to copy the token into its backups.
#[test]
fn nothing_is_replaced_if_that_does_not_get_rid_of_the_token() {
    let cloud = cloud_that(protected);
    let vault = Vault::with_leaked_token(&cloud, "backups/1/.cloud.json");
    let path = vault.dir.path().join("backups/1/.cloud.json");
    std::fs::write(vault.dir.path().join(".gitignore"), "").unwrap();
    std::fs::write(path, "{}").unwrap();
    vault.play("five");
    let before = vault.tip("main");
    let (result, replaced) = vault.upload();
    assert!(result.unwrap_err().starts_with("GitHub refused the upload"));
    assert!(replaced.is_empty());
    assert_eq!(vault.tip("main"), before);
}

/// The game goes on while it uploads.
#[test]
fn a_snapshot_made_while_the_timeline_is_replaced_is_kept() {
    let playing: Arc<Mutex<Option<Vault>>> = Arc::default();
    let player = playing.clone();
    let cloud = cloud_that(move |repo, new| {
        let refusal = protected(repo, new);
        let vault = player.lock().unwrap();
        let vault = vault.as_ref().unwrap();
        if refusal.is_none() && vault.snapshots("main") == 5 {
            vault.play("five");
        }
        refusal
    });
    let vault = Vault::with_leaked_token(&cloud, ".cloud.json");
    let dir = vault.dir.path().to_path_buf();
    *playing.lock().unwrap() = Some(vault);

    let mut replaced: Vec<String> = Vec::new();
    let result = cloud::push_all_branches(&dir, "token", &mut replaced);
    assert_eq!((result, replaced.len()), (Ok(()), 1));
    let vault = playing.lock().unwrap().take().unwrap();
    assert_eq!(vault.snapshots("main"), 1);
    let git = vault.git();
    let hero = git.revparse_single("main:hero.json").unwrap();
    assert_eq!(hero.as_blob().unwrap().content(), b"five");
    let in_cloud = Repository::open(cloud.dir.path()).unwrap();
    let uploaded = in_cloud.refname_to_id("refs/heads/main").unwrap();
    assert_eq!(uploaded, vault.tip("main"));
}

/// Another computer uploads between the refusal and the second try.
#[test]
fn replacing_a_timeline_does_not_overwrite_news_in_the_cloud() {
    let cloud = cloud_that(|repo, new| {
        let refusal = protected(repo, new);
        if refusal.is_some() {
            let first = repo.revparse_single(&format!("{new}~3")).unwrap().id();
            repo.reference("refs/heads/main", first, true, "other computer")
                .unwrap();
        }
        refusal
    });
    let vault = Vault::with_leaked_token(&cloud, ".cloud.json");
    let before = vault.tip("main");
    let (result, replaced) = vault.upload();
    assert!(result.is_err() && replaced.is_empty());
    assert_eq!(vault.tip("main"), before);
    let in_cloud = Repository::open(cloud.dir.path()).unwrap();
    let uploaded = in_cloud.refname_to_id("refs/heads/main").unwrap();
    assert_ne!(uploaded, before);
    assert_eq!(
        in_cloud.graph_ahead_behind(before, uploaded).unwrap(),
        (3, 0)
    );
}
