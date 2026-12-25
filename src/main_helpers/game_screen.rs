//! Takes over the terminal for the game, and gives it back however the game ends.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};

use ratatui::crossterm::cursor::Show;
use ratatui::crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::crossterm::ExecutableCommand;

static IN_USE: AtomicBool = AtomicBool::new(false);

/// The full screen view. Dropping it gives the terminal back, so an error that
/// leaves `main()` is printed to a normal terminal.
pub struct GameScreen(());

impl GameScreen {
    /// Call this once, from the thread that runs the game.
    pub fn enter() -> io::Result<Self> {
        let screen = Self::claim();
        enable_raw_mode()?;
        io::stdout().execute(EnterAlternateScreen)?;
        Ok(screen)
    }

    /// A crash prints its message before anything is dropped, so the panic hook
    /// has to give the terminal back first. A crash on another thread does not
    /// end the game: whoever waits for that thread reports it, and its message
    /// would only be printed across the game.
    fn claim() -> Self {
        IN_USE.store(true, Ordering::SeqCst);
        let game_thread = std::thread::current().id();
        let print_message = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            if std::thread::current().id() == game_thread {
                give_back();
            } else if IN_USE.load(Ordering::SeqCst) {
                return;
            }
            print_message(info);
        }));
        Self(())
    }
}

impl Drop for GameScreen {
    fn drop(&mut self) {
        give_back();
    }
}

/// Runs once. Ignores errors: the terminal may be gone, and there is nothing
/// else to try.
fn give_back() {
    if IN_USE.swap(false, Ordering::SeqCst) {
        let _ = disable_raw_mode();
        let mut stdout = io::stdout();
        let _ = stdout.execute(LeaveAlternateScreen);
        let _ = stdout.execute(Show);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::{Command, Stdio};

    const LEAVE: &str = "\x1b[?1049l";
    const CASE: &str = "QUEST_TEST_GAME_SCREEN";

    /// Not a test by itself. `output_of` runs it in a process of its own,
    /// because it crashes and changes the panic hook of the whole process.
    #[test]
    fn child() {
        let Ok(case) = std::env::var(CASE) else {
            return;
        };
        // Not `enter()`: there may be no terminal here.
        let _screen = GameScreen::claim();
        match case.as_str() {
            "game" => panic!("the game crashed"),
            "background" => {
                let thread = std::thread::spawn(|| panic!("the background crashed"));
                assert!(thread.join().is_err());
                println!("still playing");
            }
            _ => unreachable!(),
        }
    }

    /// Everything the child prints, in the order in which it reaches the terminal.
    fn output_of(case: &str) -> String {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("output");
        let output = std::fs::File::create(&path).unwrap();
        Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "main_helpers::game_screen::tests::child"])
            .arg("--nocapture")
            .env(CASE, case)
            .stdin(Stdio::null())
            .stdout(output.try_clone().unwrap())
            .stderr(output)
            .status()
            .unwrap();
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn a_crash_gives_the_terminal_back_and_then_prints_its_message() {
        let output = output_of("game");
        let leave = output.find(LEAVE).expect("terminal not given back");
        let message = output.find("the game crashed").expect("no message");
        assert!(leave < message, "{output}");
        assert_eq!(output.matches(LEAVE).count(), 1, "{output}");
    }

    #[test]
    fn a_crash_in_the_background_leaves_the_running_game_alone() {
        let output = output_of("background");
        assert!(!output.contains("the background crashed"), "{output}");
        let playing = output.find("still playing").expect("the game stopped");
        let leave = output.find(LEAVE).expect("terminal not given back");
        assert!(playing < leave, "{output}");
    }
}
