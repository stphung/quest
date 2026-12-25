//! Opens a hero's crossing and colony, and finds the way on when one of the
//! files is missing or damaged (#902).
//!
//! A hero that has just launched has neither file, and that is normal. In every
//! other case the player reads one message that says what happened. A damaged
//! file is moved aside, never overwritten. What nobody can know any more starts
//! again; no number is made up.

use super::colony::{ColonyState, INITIAL_SOULS};
use super::persistence::{self, Found, HeroFile};
use super::scenes::with_commas;
use super::voyage::VoyageState;
use super::SceneModal;
use crate::core::clock::UtcTime;
use crate::core::game_state::GameState;
use std::path::Path;

/// What the Voyage goes on with.
pub struct Crossing {
    pub voyage: VoyageState,
    pub colony: Option<ColonyState>,
}

/// Load the hero's crossing and colony, or begin the maiden voyage.
///
/// If something was lost, the message about it is saved with the voyage at once,
/// so that it is told only one time. With `may_save` off (`--debug`), nothing in
/// the folder changes.
pub fn open_crossing(
    quest_dir: &Path,
    hero: &GameState,
    seed: u64,
    now: UtcTime,
    may_save: bool,
) -> Crossing {
    let id = &hero.character_id;
    let voyage: Found<VoyageState> = persistence::find(quest_dir, id);
    let colony: Found<ColonyState> = persistence::find(quest_dir, id);
    let damaged = Damaged {
        voyage: voyage.damaged.is_some(),
        colony: colony.damaged.is_some(),
    };
    let (mut crossing, loss) = go_on(voyage.state, colony.state, damaged, hero, seed, now);
    let Some(loss) = loss else {
        return crossing;
    };

    let mut text = vec![loss.cause(damaged), loss.way_on];
    let files = [
        voyage
            .damaged
            .map(|path| keep::<VoyageState>(quest_dir, id, &path, may_save)),
        colony
            .damaged
            .map(|path| keep::<ColonyState>(quest_dir, id, &path, may_save)),
    ];
    text.extend(where_they_are(files.into_iter().flatten().collect()));
    text.push("The Time Vault on the start screen may have an earlier save.".to_string());
    let message = SceneModal {
        title: loss.title.to_string(),
        body: text.join(" "),
    };
    let pages = &mut crossing.voyage.pages;
    if pages.message.is_none() {
        pages.message = Some(message);
    } else {
        pages.waiting.push_front(message);
    }

    if may_save {
        if let Some(colony) = &crossing.colony {
            let _ = persistence::save_colony_in(quest_dir, colony);
        }
        let _ = persistence::save_voyage_in(quest_dir, &crossing.voyage);
    }
    crossing
}

/// Which of the hero's own files can't be read.
#[derive(Clone, Copy)]
struct Damaged {
    voyage: bool,
    colony: bool,
}

/// What the player has to be told.
struct Loss {
    title: &'static str,
    voyage: bool,
    colony: bool,
    way_on: String,
}

impl Loss {
    fn cause(&self, damaged: Damaged) -> String {
        let word = |damaged| if damaged { "damaged" } else { "missing" };
        let (voyage, colony) = (word(damaged.voyage), word(damaged.colony));
        match (self.voyage, self.colony) {
            (true, true) if voyage == colony => {
                format!("The voyage and colony files are {voyage}.")
            }
            (true, true) => {
                format!("The voyage file is {voyage}, and the colony file is {colony}.")
            }
            (true, false) => format!("The voyage file is {voyage}."),
            (false, _) => format!("The colony file is {colony}."),
        }
    }
}

/// The way on from what could be loaded. No loss means that nothing is wrong.
fn go_on(
    voyage: Option<VoyageState>,
    colony: Option<ColonyState>,
    damaged: Damaged,
    hero: &GameState,
    seed: u64,
    now: UtcTime,
) -> (Crossing, Option<Loss>) {
    match (voyage, colony) {
        // Damaged, and still loaded: from the shared file of an older version.
        (Some(voyage), Some(colony)) => {
            let loss = (damaged.voyage || damaged.colony).then(|| Loss {
                title: "An older save was used",
                voyage: damaged.voyage,
                colony: damaged.colony,
                way_on: "An older copy was there and took its place.".to_string(),
            });
            let colony = Some(colony);
            (Crossing { voyage, colony }, loss)
        }

        // The colony says that the ship got to the Tree. Starting over would
        // deliver a second first crossing.
        (None, Some(mut colony)) => {
            let harbor = if colony.era_over() {
                "The ship lies in the quiet harbor"
            } else {
                if colony.dock.is_none() {
                    colony.dock(now);
                }
                "The ship is at the Tree, and the Dock is open"
            };
            let loss = Loss {
                title: "The voyage was lost",
                voyage: true,
                colony: damaged.colony,
                way_on: format!(
                    "{harbor}. The colony is as it was. The log, the refits, and the crew \
                     found on the way are gone; the first three are aboard."
                ),
            };
            let voyage = VoyageState::moored_at_the_tree(seed, now, &colony);
            let colony = Some(colony);
            (Crossing { voyage, colony }, Some(loss))
        }

        (None, None) => {
            let had_colony = damaged.colony || hero.vessel_arrived;
            let loss = (damaged.voyage || had_colony).then(|| Loss {
                title: "The voyage was lost",
                voyage: true,
                colony: had_colony,
                way_on: format!(
                    "The ship starts again at the Last Harbor{}. Your hero is as before.",
                    if had_colony { ", with no colony" } else { "" }
                ),
            });
            let mut voyage = VoyageState::begin(hero.character_id.clone(), seed, now);
            // Who starts again has read the opening, and should see what happened.
            voyage.intro_pending = loss.is_none();
            (
                Crossing {
                    voyage,
                    colony: None,
                },
                loss,
            )
        }

        (Some(voyage), None) => without_colony(voyage, damaged, hero, now),
    }
}

/// The voyage is there and the colony isn't. On the maiden voyage that is
/// normal. After that, the ship could never leave the Tree again without one.
fn without_colony(
    mut voyage: VoyageState,
    damaged: Damaged,
    hero: &GameState,
    now: UtcTime,
) -> (Crossing, Option<Loss>) {
    let ferry_run = voyage.crossing_number > 1;
    let landed = voyage.finale_shown;
    let had_colony = damaged.colony || ((ferry_run || landed) && !voyage.colony_lost);
    let mut colony = None;
    let way_on = if !had_colony {
        "An older copy was there and took its place.".to_string()
    } else if landed && ferry_run && hero.last_crossing_complete {
        // Counting again would open the era again.
        voyage.colony_lost = true;
        "Its numbers are gone. The era stays over, and the ship stays in the harbor.".to_string()
    } else if landed || ferry_run {
        let mut new = ColonyState::found(voyage.character_id.clone());
        new.drive_level = ColonyState::drive_level_for(voyage.drive_time_mult);
        let start = if landed {
            // The landfall again, as it was settled the first time.
            let people = if ferry_run {
                voyage.passengers
            } else {
                voyage.aboard_count() as u32
            };
            let days = voyage.day_index();
            new.deliver_crossing(people, days, days * 10, days);
            new.dock(now);
            format!("the {} people of this landfall", with_commas(people.into()))
        } else {
            format!("all {} people to carry over", with_commas(INITIAL_SOULS))
        };
        colony = Some(new);
        let yards = if ferry_run {
            "The yards start again too, but the ship keeps the Drive she sailed with."
        } else {
            "What the yards built since is gone."
        };
        format!("A new colony starts, with {start}. {yards}")
    } else {
        "The voyage goes on, and a new colony starts when the ship arrives.".to_string()
    };
    let loss = (had_colony || damaged.voyage).then_some(Loss {
        title: if had_colony {
            "The colony was lost"
        } else {
            "An older save was used"
        },
        voyage: damaged.voyage,
        colony: had_colony,
        way_on,
    });
    (Crossing { voyage, colony }, loss)
}

/// Where a damaged file is after [`keep`].
enum Kept {
    Aside(String),
    InPlace(String),
}

fn keep<T: HeroFile>(quest_dir: &Path, character_id: &str, path: &Path, may_save: bool) -> Kept {
    if may_save {
        if let Ok(name) = persistence::set_aside::<T>(quest_dir, character_id, path) {
            return Kept::Aside(name);
        }
    }
    Kept::InPlace(persistence::file_name(path))
}

fn where_they_are(files: Vec<Kept>) -> Option<String> {
    let moved = files.iter().all(|file| matches!(file, Kept::Aside(_)));
    let names: Vec<_> = files
        .into_iter()
        .map(|file| match file {
            Kept::Aside(name) | Kept::InPlace(name) => name,
        })
        .collect();
    let now = if moved { "now " } else { "" };
    match names.len() {
        0 => None,
        1 => Some(format!(
            "The damaged file is {now}{} in the save folder.",
            names[0]
        )),
        _ => Some(format!(
            "The damaged files are {now}{} in the save folder.",
            names.join(" and ")
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::clock::SignedDuration;
    use crate::vessel::persistence::{load_colony_in, load_voyage_in};
    use crate::vessel::persistence::{save_colony_in, save_voyage_in};
    use crate::vessel::voyage::VoyagePhase;
    use std::fs;
    use std::path::PathBuf;

    const ID: &str = "00000000-0000-4000-8000-000000000001";

    fn t0() -> UtcTime {
        "2026-07-03T12:00:00Z".parse().unwrap()
    }

    /// A hero that has launched, with a save folder.
    struct Game {
        dir: tempfile::TempDir,
        hero: GameState,
    }

    impl Game {
        fn new() -> Self {
            let mut hero = GameState::new("Astrid".to_string(), 0);
            hero.character_id = ID.to_string();
            hero.vessel_launched = true;
            let dir = tempfile::tempdir().unwrap();
            Game { dir, hero }
        }

        /// One that has a colony, `crossings` landfalls in, and is at the Tree.
        fn docked(crossings: u32) -> Self {
            let mut game = Game::new();
            game.hero.vessel_arrived = true;
            let mut colony = ColonyState::found(ID.to_string());
            for _ in 0..crossings {
                colony.deliver_crossing(600, 10, 100, 10);
            }
            colony.drive_level = 3;
            colony.dock(t0());
            let mut voyage = VoyageState::begin(ID.to_string(), 5, t0());
            if crossings > 1 {
                voyage = VoyageState::begin_ferry(&voyage, 5, t0(), &colony, 1.0);
            }
            voyage.intro_pending = false;
            voyage.finale_shown = true;
            voyage.phase = VoyagePhase::Arrived { at_min: 38 * 1440 };
            save_colony_in(game.dir.path(), &colony).unwrap();
            save_voyage_in(game.dir.path(), &voyage).unwrap();
            game
        }

        fn path(&self, kind: &str) -> PathBuf {
            self.dir.path().join(format!("{kind}-{ID}.json"))
        }

        fn lose(&self, kind: &str, damaged: bool) {
            if damaged {
                fs::write(self.path(kind), format!("{{{{{kind}")).unwrap();
            } else {
                fs::remove_file(self.path(kind)).unwrap();
            }
        }

        fn open(&self) -> Crossing {
            open_crossing(self.dir.path(), &self.hero, 9, t0(), true)
        }

        /// Open, and check that the message is told once, in full.
        fn open_and_read(&self, damaged: bool) -> (Crossing, String) {
            let mut first = self.open();
            let message = first.voyage.pages.message.take().expect("a message");
            assert!(message.body.contains("Time Vault"), "{}", message.body);
            assert_eq!(
                message.body.contains(".json.damaged"),
                damaged,
                "{}",
                message.body
            );
            // Closed without reading: the message is on disk.
            assert_eq!(self.open().voyage.pages.message, Some(message.clone()));
            // Read: it is gone for good.
            save_voyage_in(self.dir.path(), &first.voyage).unwrap();
            assert!(self.open().voyage.pages.is_empty());
            (first, format!("{}: {}", message.title, message.body))
        }

        fn aside(&self, kind: &str) -> String {
            let path = self.dir.path().join(format!("{kind}-{ID}.json.damaged"));
            fs::read_to_string(path).unwrap()
        }

        fn colony(&self) -> ColonyState {
            load_colony_in(self.dir.path(), ID).unwrap()
        }
    }

    #[test]
    fn a_new_hero_begins_the_maiden_voyage_without_a_message() {
        let game = Game::new();
        let new = game.open();
        assert_eq!(new.voyage.crossing_number, 1);
        assert!(new.voyage.intro_pending && new.voyage.pages.is_empty());
        assert!(new.colony.is_none());

        // The same on the way there, before there is a colony.
        save_voyage_in(game.dir.path(), &new.voyage).unwrap();
        let again = game.open();
        assert!(again.voyage.pages.is_empty() && again.colony.is_none());
    }

    #[test]
    fn a_whole_save_opens_as_it_is() {
        let game = Game::docked(3);
        let before = (
            fs::read(game.path("voyage")).unwrap(),
            fs::read(game.path("colony")).unwrap(),
        );
        let open = game.open();
        assert!(open.voyage.pages.is_empty());
        assert_eq!(open.colony, Some(game.colony()));
        let after = (
            fs::read(game.path("voyage")).unwrap(),
            fs::read(game.path("colony")).unwrap(),
        );
        assert_eq!(before, after);
    }

    #[test]
    fn a_lost_voyage_with_a_colony_goes_on_at_the_tree() {
        for damaged in [false, true] {
            let game = Game::docked(3);
            let before = game.colony();
            game.lose("voyage", damaged);
            let (mut open, text) = game.open_and_read(damaged);
            assert!(text.contains("The colony is as it was"), "{text}");
            if damaged {
                assert_eq!(game.aside("voyage"), "{{voyage");
            }

            let colony = open.colony.unwrap();
            assert_eq!(colony, before, "nothing the colony holds changes");
            assert_eq!(game.colony(), before);

            // Moored, with nothing left to tell or to deliver.
            let v = &mut open.voyage;
            v.tick(t0() + SignedDuration::from_hours(24 * 30));
            assert!(v.arrived() && !v.intro_pending);
            assert!(v.take_finale_playback().is_none());
            assert!(v.take_soul_events().is_empty(), "no story is told again");
            assert_eq!(v.aboard_count(), 3);
            assert_eq!(v.day_index(), 10, "the last crossing's days");

            // The next jump is the one the colony would have made anyway.
            let next = VoyageState::begin_ferry(v, 1, t0(), &colony, 1.0);
            let maiden = VoyageState::begin(ID.to_string(), 1, t0());
            let undamaged = VoyageState::begin_ferry(&maiden, 1, t0(), &colony, 1.0);
            assert_eq!(next.crossing_number, undamaged.crossing_number);
            assert_eq!(next.passengers, colony.next_expedition());
        }
    }

    /// Lost at sea, the ship is back in the Dock, and the glass charges from now.
    #[test]
    fn a_voyage_lost_at_sea_opens_the_dock() {
        let game = Game::docked(3);
        let mut before = game.colony();
        before.undock();
        save_colony_in(game.dir.path(), &before).unwrap();
        game.lose("voyage", true);
        let (open, _) = game.open_and_read(true);
        before.dock(t0());
        assert_eq!(open.colony, Some(before));
    }

    #[test]
    fn a_voyage_lost_after_the_ending_lies_in_the_quiet_harbor() {
        for damaged in [false, true] {
            let mut game = Game::docked(3);
            game.hero.last_crossing_complete = true;
            let mut before = game.colony();
            before.souls_remaining = 0;
            before.era_end_shown = true;
            before.undock();
            save_colony_in(game.dir.path(), &before).unwrap();
            game.lose("voyage", damaged);
            let (open, text) = game.open_and_read(damaged);
            assert!(text.contains("quiet harbor"), "{text}");
            assert!(open.voyage.arrived());
            assert_eq!(open.colony, Some(before));
        }
    }

    #[test]
    fn a_damaged_first_voyage_starts_again() {
        let game = Game::new();
        save_voyage_in(game.dir.path(), &game.open().voyage).unwrap();
        game.lose("voyage", true);
        let (open, text) = game.open_and_read(true);
        assert!(text.contains("The voyage file is damaged."), "{text}");
        assert!(!text.contains("colony"), "there was none yet: {text}");
        assert_eq!(open.voyage.crossing_number, 1);
        assert!(!open.voyage.intro_pending && open.colony.is_none());
    }

    #[test]
    fn with_both_lost_everything_starts_again() {
        for (voyage, colony, cause) in [
            (true, true, "The voyage and colony files are damaged."),
            (false, false, "The voyage and colony files are missing."),
            (
                true,
                false,
                "The voyage file is damaged, and the colony file is missing.",
            ),
        ] {
            let game = Game::docked(3);
            game.lose("voyage", voyage);
            game.lose("colony", colony);
            let (open, text) = game.open_and_read(voyage || colony);
            assert!(text.contains(cause), "{text}");
            assert_eq!(open.voyage.crossing_number, 1);
            assert!(open.colony.is_none());
        }
    }

    /// The maiden landfall is settled again from the voyage. Without a colony,
    /// the ship could never leave the Tree.
    #[test]
    fn a_colony_lost_after_the_first_landfall_is_settled_again() {
        for damaged in [false, true] {
            let game = Game::docked(1);
            game.lose("colony", damaged);
            let (open, text) = game.open_and_read(damaged);
            assert!(text.contains("the 3 people of this landfall"), "{text}");
            let mut settled = ColonyState::found(ID.to_string());
            settled.deliver_crossing(3, 38, 380, 38);
            settled.dock(t0());
            assert_eq!(open.colony, Some(settled.clone()));
            assert_eq!(game.colony(), settled);
        }
    }

    #[test]
    fn a_colony_lost_in_the_ferry_era_starts_again_with_the_drive() {
        // At the Tree, with the people of this landfall.
        let game = Game::docked(3);
        game.lose("colony", true);
        let people = game.open().voyage.passengers;
        let game = Game::docked(3);
        game.lose("colony", true);
        let (open, _) = game.open_and_read(true);
        let colony = open.colony.unwrap();
        assert_eq!(colony.drive_level, 3);
        assert_eq!(colony.souls_delivered, u64::from(people));
        assert_eq!(colony.crossings_completed, 1);
        assert!(colony.dock.is_some());

        // At sea, with those people still aboard.
        let game = Game::docked(3);
        let mut voyage = load_voyage_in(game.dir.path(), ID).unwrap();
        voyage.finale_shown = false;
        voyage.phase = VoyageState::begin(ID.to_string(), 1, t0()).phase;
        save_voyage_in(game.dir.path(), &voyage).unwrap();
        game.lose("colony", false);
        let (open, text) = game.open_and_read(false);
        assert!(text.contains("all 100,000 people to carry over"), "{text}");
        assert_eq!(open.voyage.passengers, voyage.passengers);
        let colony = open.colony.unwrap();
        assert_eq!((colony.souls_delivered, colony.drive_level), (0, 3));
        assert!(colony.dock.is_none());
    }

    /// A new colony would open the era again.
    #[test]
    fn a_colony_lost_after_the_ending_is_not_started_again() {
        for damaged in [false, true] {
            let mut game = Game::docked(3);
            game.hero.last_crossing_complete = true;
            game.lose("colony", damaged);
            let (open, text) = game.open_and_read(damaged);
            assert!(text.contains("The era stays over"), "{text}");
            assert!(open.voyage.colony_lost && open.colony.is_none());
            assert!(!game.path("colony").exists());
        }
    }

    #[test]
    fn a_damaged_colony_on_the_maiden_voyage_changes_nothing_else() {
        let game = Game::new();
        save_voyage_in(game.dir.path(), &game.open().voyage).unwrap();
        fs::write(game.path("colony"), "{{colony").unwrap();
        let (open, text) = game.open_and_read(true);
        assert!(text.contains("The voyage goes on"), "{text}");
        assert!(open.colony.is_none() && open.voyage.crossing_number == 1);
        assert_eq!(game.aside("colony"), "{{colony");
    }

    /// Older versions had one file for all heroes. It is the older of the two.
    #[test]
    fn an_older_copy_in_the_shared_file_is_used() {
        let game = Game::docked(3);
        let voyage = fs::read(game.path("voyage")).unwrap();
        fs::write(game.dir.path().join("voyage.json"), &voyage).unwrap();
        game.lose("voyage", true);
        let (open, text) = game.open_and_read(true);
        assert!(text.contains("An older copy"), "{text}");
        assert_eq!(open.voyage.voyage_seed, 5);
        assert_eq!(game.aside("voyage"), "{{voyage");
    }

    #[test]
    fn debug_mode_leaves_the_files_alone() {
        let game = Game::docked(3);
        game.lose("voyage", true);
        let open = open_crossing(game.dir.path(), &game.hero, 9, t0(), false);
        let text = open.voyage.pages.message.unwrap().body;
        assert!(text.contains(&format!("voyage-{ID}.json in")), "{text}");
        assert_eq!(fs::read(game.path("voyage")).unwrap(), b"{{voyage");
        assert_eq!(fs::read_dir(game.dir.path()).unwrap().count(), 2);
    }

    /// A page the player had not read yet comes after the message.
    #[test]
    fn unread_pages_stay() {
        let game = Game::docked(3);
        let mut voyage = load_voyage_in(game.dir.path(), ID).unwrap();
        let page = |title: &str| SceneModal {
            title: title.to_string(),
            body: String::new(),
        };
        voyage.pages.message = Some(page("open"));
        voyage.pages.waiting.push_back(page("next"));
        save_voyage_in(game.dir.path(), &voyage).unwrap();
        game.lose("colony", false);
        let pages = game.open().voyage.pages;
        let waiting: Vec<_> = pages.waiting.iter().map(|p| p.title.as_str()).collect();
        assert_eq!(pages.message, Some(page("open")));
        assert_eq!(waiting, ["The colony was lost", "next"]);
    }
}
