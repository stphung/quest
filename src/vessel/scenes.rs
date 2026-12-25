//! Arrival Scenes — Act 2's authored content (sub-project 4).
//!
//! A scene is beats of text plus a payout, recolored deterministically by
//! state (who is aboard, which road brought you, the trim, what you know).
//! Scenes are payoff, never tests: no option menus, no dice. The only
//! interactive moments are doors the design sanctions — asks (spec 3) and
//! refits (engine logic in `voyage.rs`, not scene data).
//!
//! See `openspec/specs/vessel-act2/spec.md`.

use super::route::{self, Chapter, RoadId, RumorId, WaypointId};
use super::souls::SoulId;
use super::voyage::{PortsPassed, Trim};

/// A deterministic, state-derived condition for a color line. Pure —
/// the same save always reads the same.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColorKey {
    SoulAboard(SoulId),
    ArrivedBy(RoadId),
    TrimIs(Trim),
    KnowsRumor(RumorId),
    /// The leg that brought you here included a drift.
    Drifted,
}

/// What completing the scene pays. Applied exactly once, at play time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScenePayout {
    pub provisions: u16,
    pub rumor: Option<RumorId>,
    /// Keepsakes have no mechanics: mementos for the manifest (spec 7).
    pub keepsake: Option<&'static str>,
}

const fn pay(provisions: u16) -> ScenePayout {
    ScenePayout {
        provisions,
        rumor: None,
        keepsake: None,
    }
}

/// An authored arrival scene: 1–4 beats, color lines, one payout.
#[derive(Debug, Clone, Copy)]
pub struct SceneDef {
    pub beats: &'static [&'static str],
    /// Matching lines append as extra paragraphs, in authored order.
    pub colors: &'static [(ColorKey, &'static str)],
    pub payout: ScenePayout,
}

/// Scenes indexed by waypoint id (1:1 with `route::WAYPOINTS`).
pub fn scene_def(waypoint: WaypointId) -> &'static SceneDef {
    &SCENES[waypoint.0 as usize]
}

/// The drift-recovery scene, one per chapter: the same event reads
/// differently in the Shallows than the Starless Deep.
pub fn recovery_scene(chapter: Chapter) -> (&'static str, &'static str) {
    match chapter {
        Chapter::Shallows => (
            "The hold, refilled",
            "Two days adrift in known water. Runa's hand-lines and a passing \
             kelp-cutter's charity put food back in the hold. Nobody says \
             'lesson'; everybody thinks it.",
        ),
        Chapter::DriftRoads => (
            "What the current brought",
            "The drift road drifts you. A crate of ship's biscuit, sealed and \
             sound, bumps the hull on the second morning — flotsam from some \
             luckier or unluckier ship. The hold takes it gratefully.",
        ),
        Chapter::StarlessDeep => (
            "The deep provides, coldly",
            "Adrift in the dark. On the second night something vast passes \
             beneath and leaves a wake of stunned pale fish. The crew gathers \
             them in silence and does not discuss the courtesy.",
        ),
        Chapter::RootsOfLight => (
            "Root-fall",
            "Adrift among the roots. Fruit falls from branches that have no \
             business overhanging open water, and keeps falling until the \
             hold stops echoing. The Tree, it seems, feeds pilgrims.",
        ),
    }
}

/// The whole route's scenes. Compact on purpose: base beats carry the
/// place; color lines carry the crossing's particulars.
pub const SCENES: [SceneDef; 38] = [
    // W0 — The Last Harbor
    SceneDef {
        beats: &[
            "The pier lights dim behind you, one window at a time, as the \
             keepers walk the shore road home. Nobody waves twice. There is \
             nothing left to wave at: the Vessel is the last thing this \
             harbor will ever launch.",
            "The harbormaster's ledger lies open on the bollard, a pen \
             across it. The last entry is you. The hold is filled to the \
             chalk line without a word about payment.",
        ],
        colors: &[],
        payout: pay(0), // launches full; the pier gave everything already
    },
    // W1 — The Lightship Vigil
    SceneDef {
        beats: &[
            "The lightship rides its ancient mooring, lamp turning for \
             traffic that stopped coming years ago. Its keeper takes your \
             lines with the ease of someone who has decided not to be \
             surprised by anything again.",
            "She trades stores for news and finds your news wanting. 'A \
             tree,' she says, tasting it. 'Well. Somebody should see about \
             that.'",
        ],
        colors: &[(
            ColorKey::SoulAboard(SoulId(2)),
            "Runa knows the keeper's knock. They talk bait and weather for \
             an hour, the way old friends discuss everything else.",
        )],
        payout: ScenePayout {
            provisions: 12,
            rumor: None,
            keepsake: Some("a spare wick from the last lightship"),
        },
    },
    // W2 — The Shoal Markets
    SceneDef {
        beats: &["Rafts lashed to rafts lashed to a drowned customs house. \
             Everything is for sale, mostly fish, some of it honestly. The \
             market treats the end of the world as a supply problem, which, \
             it observes, it always was."],
        colors: &[(
            ColorKey::TrimIs(Trim::Run),
            "Word of your pace precedes you; a fishwife charges you the \
             hurry tax and does not pretend otherwise.",
        )],
        payout: pay(25),
    },
    // W3 — The Drowned Choir
    SceneDef {
        beats: &[
            "Steeples break the surface like reeds. At dusk the evening \
             office rises from below, note-perfect, patient — the parishes \
             kept their appointment with God and merely changed address.",
            "The crew doesn't fish these waters. It would feel like \
             stealing from a collection plate.",
        ],
        colors: &[(
            ColorKey::SoulAboard(SoulId(4)),
            "Sefa answers the office from the rail, the descant line. Below, \
             the singing pauses — then makes room for her.",
        )],
        payout: pay(14),
    },
    // W4 — Graywater Anchorage
    SceneDef {
        beats: &[
            "Half-sunk cranes, one working slip, and a shipwright who looks \
             at the Vessel the way a doctor looks at an interesting X-ray. \
             'Loom-woven,' she says. 'I've heard of these. Hold still.'",
        ],
        colors: &[],
        payout: pay(18),
    },
    // W5 — The Kelp Meadows
    SceneDef {
        beats: &[
            "Green fields under the hull, combed by the current. Gulls, \
             actual gulls. For an afternoon it is almost like land, and the \
             crew lies on deck pretending it is.",
        ],
        colors: &[(
            ColorKey::Drifted,
            "After the empty days, the meadows read as a promise kept: the \
             world still has pantries.",
        )],
        payout: pay(18),
    },
    // W6 — The Tollgate
    SceneDef {
        beats: &[
            "A chain across the strait, and a booth that has outlived three \
             empires and intends to outlive the sea. The keeper takes \
             payment in stores, stories, or song — the rate card, carved in \
             slate, predates money twice.",
        ],
        colors: &[(
            ColorKey::KnowsRumor(RumorId(0)),
            "You knew about the singing. The chain drops before the coin \
             purse opens, and the keeper looks almost disappointed.",
        )],
        payout: pay(12),
    },
    // W7 — Candlewick Light
    SceneDef {
        beats: &[
            "The last lighthouse that still answers when hailed. Its lamp \
             room smells of hot brass and stubbornness. The keeper signs \
             the visitors' book for you — the previous entry is nine years \
             old.",
        ],
        colors: &[
            (
                ColorKey::SoulAboard(SoulId(3)),
                "Maren and the keeper speak the lamp-trade's shorthand late \
                 into the night. In the morning the light burns whiter.",
            ),
            (
                ColorKey::ArrivedBy(RoadId(7)),
                "The keeper heard the Tollgate chain drop this morning and \
                 has been expecting you since. News still travels the old \
                 strait faster than hulls do.",
            ),
        ],
        payout: pay(18),
    },
    // W8 — The Salt Orchard
    SceneDef {
        beats: &[
            "Trees of crusted white stand in tide-rows, heavy with fruit \
             that keeps forever and tastes like the memory of apricots. \
             Windfall is free; picking is stealing. The orchard makes the \
             distinction clear without a single sign.",
        ],
        colors: &[],
        payout: ScenePayout {
            provisions: 18,
            rumor: None,
            keepsake: Some("a jar of salt-orchard preserve"),
        },
    },
    // W9 — The Ossuary Reef
    SceneDef {
        beats: &[
            "The reef is white and it is not coral. The lead line comes up \
             wrong twice, then right in a way that is worse. Passage is \
             single-file, slow, over the drowned dead of a war nobody won.",
        ],
        colors: &[],
        payout: pay(0), // the reef gives nothing freely; the ledger speaks
    },
    // W10 — The Shallows Gate
    SceneDef {
        beats: &[
            "Two pillars, older than the charts that mark them. Between \
             them the water changes color and, the crew agrees without \
             discussing it, intent.",
            "Behind you: every light you have ever known. Ahead: the Drift \
             Roads. The Vessel pauses at the line like a swimmer at the \
             cold end of the pool, and then goes.",
        ],
        colors: &[],
        payout: pay(16),
    },
    // W11 — First Drift
    SceneDef {
        beats: &["The current takes the hull like a hand takes an elbow — \
             polite, unrefusable. Steering becomes negotiation. The crew \
             learns the Drift Roads' first law: you don't sail them, you \
             are walked by them."],
        colors: &[],
        payout: pay(16),
    },
    // W12 — The Wandering Fair
    SceneDef {
        beats: &[
            "A fair that drifts where it pleases; tonight it pleases to \
             meet you. Lanterns, frying oil, a wheel of fortune with the \
             fortune painted out. Nobody asks where you're going — bad form \
             at the end of the world.",
            "Stores are cheap. Gossip is free and worth exactly that, \
             except when it isn't.",
        ],
        colors: &[],
        payout: ScenePayout {
            provisions: 25,
            rumor: None,
            keepsake: Some("a fair ribbon, unfaded"),
        },
    },
    // W13 — The Mirrorcalm
    SceneDef {
        beats: &[
            "Water so still the stars double, and the Vessel hangs between \
             two skies. The crew speaks in whispers, unasked. Even the hull \
             creaks apologetically.",
        ],
        colors: &[(
            ColorKey::TrimIs(Trim::Mourn),
            "In the doubled starlight, the names you sail for feel briefly \
             present, standing just behind each shoulder, approving.",
        )],
        payout: pay(18),
    },
    // W14 — Saint Elm's Rest
    SceneDef {
        beats: &[
            "A hospice for ships. They ask no questions except 'where does \
             it hurt,' and they ask it of hulls and crews alike. The yard \
             mends your seams; the kitchen mends the rest.",
        ],
        colors: &[],
        payout: pay(18),
    },
    // W15 — The Hungry Narrows
    SceneDef {
        beats: &[
            "Cliffs close in until the sky is a river overhead. The water \
             runs fast and takes its fee in stores — a barrel snatched by a \
             standing wave, flour damp beyond saving. The narrows are \
             honest. They are just not kind.",
        ],
        colors: &[],
        payout: pay(12),
    },
    // W16 — The Beacon Graveyard
    SceneDef {
        beats: &[
            "Dead lighthouses stand in rows on their drowned headlands, \
             lenses cataracted with salt. One of them is lying about being \
             dead: as you pass, a beam sweeps once — deliberate, tracking — \
             and goes dark again.",
        ],
        colors: &[(
            ColorKey::SoulAboard(SoulId(3)),
            "Maren logs its bearing without comment. Whatever keeps that \
             lamp, she intends it to know somebody noticed.",
        )],
        payout: pay(18),
    },
    // W17 — The Long Meander
    SceneDef {
        beats: &["The slow way around, and the water knows work songs older \
             than rope. The current hums them through the hull at night, \
             4/4, patient, the tempo of oars long gone."],
        colors: &[],
        payout: pay(20),
    },
    // W18 — The Pilgrims' Buoy
    SceneDef {
        beats: &[
            "A bell buoy hung with ribbons, tokens, and letters in oilskin \
             — every crossing that came before yours, leaving word for \
             every crossing after. The crew reads for hours and adds their \
             own.",
        ],
        colors: &[],
        payout: pay(22),
    },
    // W19 — The Crossroads Light
    SceneDef {
        beats: &["From the lantern gallery, in clear air, you can see every \
             road you didn't take — briefly, before the haze closes. The \
             keeper says everyone looks. The keeper says nobody looks \
             twice."],
        colors: &[],
        payout: pay(18),
    },
    // W20 — The Whale Roads
    SceneDef {
        beats: &[
            "Something vast keeps pace off the port side for three days. \
             It surfaces at dawn and dusk like a courtesy, and its eye, \
             when it rolls your way, holds the specific patience of a \
             grandmother watching a child carry something breakable.",
        ],
        colors: &[],
        payout: ScenePayout {
            provisions: 18,
            rumor: None,
            keepsake: Some("a knot of whale-road baleen"),
        },
    },
    // W21 — The Smugglers' Slip
    SceneDef {
        beats: &[
            "A harbor that isn't on your chart because it pays not to be. \
             Nobody asks your business; a price list is slid across the \
             counter face-down. The stores are excellent. The receipts do \
             not exist.",
        ],
        colors: &[],
        payout: pay(26),
    },
    // W22 — Drift's End
    SceneDef {
        beats: &[
            "The current sets you down like a valet and withdraws. The \
             sudden stillness rings. Ahead the water is black, unmoving, \
             and — the crew stops pretending otherwise — listening.",
            "The yard here doesn't ask where you're bound. They just check \
             every seam twice.",
        ],
        colors: &[],
        payout: pay(20),
    },
    // W23 — The Threshold
    SceneDef {
        beats: &[
            "The last place a letter can reach you, or leave you. A \
             postmaster with a candle-lit desk takes the crew's envelopes \
             one by one, stamping each like an oath.",
            "Write what you need to write. The dark ahead doesn't forward \
             mail.",
        ],
        colors: &[(
            ColorKey::TrimIs(Trim::Mourn),
            "You post the letters you have been carrying since launch — \
             the ones addressed to people who will never read them. The \
             postmaster stamps those too, without being asked.",
        )],
        payout: pay(22),
    },
    // W24 — The Last Lantern
    SceneDef {
        beats: &[
            "A lamp on a pole in the middle of nothing. Someone keeps it \
             lit: there is a rowboat, a tent on a raft, a woman who nods \
             at you as if you were the evening ferry, dead on time.",
            "She sells oil, stories, and the last stores this side of the \
             dark. She does not sell the answer to 'why do you stay.'",
        ],
        colors: &[],
        payout: pay(25),
    },
    // W25 — The Silence
    SceneDef {
        beats: &[
            "Sound stops working. Not muffled — declined. The crew writes \
             notes and holds them up; the hull's creak arrives a half \
             second late, like a translation. Whatever lives here is not \
             hostile. It is grading you on comportment.",
        ],
        colors: &[],
        payout: pay(14),
    },
    // W26 — The Choir of Bones
    SceneDef {
        beats: &[
            "In the silence, something sings anyway — a structure of white \
             spires that takes the wind (there is no wind) and turns it \
             into the alto line of a hymn nobody aboard learned and \
             everybody aboard knows.",
        ],
        colors: &[(
            ColorKey::SoulAboard(SoulId(4)),
            "Sefa listens for a long time and then says, wet-eyed, 'That's \
             ours. That's the office. How does it know the office?'",
        )],
        payout: pay(18),
    },
    // W27 — The Cold Shelf
    SceneDef {
        beats: &["Ice where no ice should be, growing in shelves from water \
             that refuses to explain itself. The stores frost inside the \
             hold. Conversation frosts too — the cold gets into sentences \
             and shortens them."],
        colors: &[],
        payout: pay(15),
    },
    // W28 — The Sleepers' Trench
    SceneDef {
        beats: &[
            "Ships at anchor in the dark, crews asleep in their bunks for \
             years, breathing slow as tides. Your lamplight crosses their \
             faces and they smile, all of them, at whatever they are \
             sailing in there.",
            "One bunk is warm and freshly empty.",
        ],
        colors: &[],
        payout: pay(18),
    },
    // W29 — The Ember Hold
    SceneDef {
        beats: &["A caldera harbor, warm as bathwater, forge-light on the \
             cliffs. The deep's one hearth. Smiths who talk to hulls, \
             kitchens that refuse to hear about rationing, beds that are \
             beds."],
        colors: &[
            (
                ColorKey::Drifted,
                "After the dark and the empty hold, the crew stands in the \
                 forge-light a long time before anyone remembers to tie up.",
            ),
            (
                ColorKey::ArrivedBy(RoadId(34)),
                "The smiths ask, carefully, whether the sleepers still \
                 smile. When you say yes, the whole yard relaxes: the warm \
                 bunk found its way home after all.",
            ),
        ],
        payout: ScenePayout {
            provisions: 22,
            rumor: None,
            keepsake: Some("an ember-hold coal that never quite cools"),
        },
    },
    // W30 — The Starless Reach
    SceneDef {
        beats: &[
            "No stars, no bottom, no horizon. Only the heading you chose, \
             and the wake proving you ever moved at all. The crew invents \
             constellations on the cabin ceiling and navigates by those.",
        ],
        colors: &[(
            ColorKey::SoulAboard(SoulId(0)),
            "Torvald stands the dark watches like a man keeping an old \
             appointment. 'Told you,' he says to it, quietly. 'Blinked.'",
        )],
        payout: pay(15),
    },
    // W31 — The Gloaming Shallows
    SceneDef {
        beats: &["Soft luminous shoals, blue-green light rising through the \
             water like a held breath released. Fish drift the glow in \
             slow congregations. The deep, being gentle — once, on \
             purpose, for you."],
        colors: &[],
        payout: pay(18),
    },
    // W32 — Deepgate
    SceneDef {
        beats: &[
            "A rift in the dark, tall as weather, and through it: green \
             light. Actual green. Leaf green. The crew lines the rail in \
             silence while the Vessel threads the gate, and the dark lets \
             you go with something that might be a bow.",
        ],
        colors: &[],
        payout: pay(18),
    },
    // W33 — First Light
    SceneDef {
        beats: &[
            "Dawn, after a chapter without one. It comes up gold through \
             water gone clear as air, and the crew — every soul, unasked, \
             off-watch or not — comes up on deck to watch it happen.",
        ],
        colors: &[],
        payout: pay(20),
    },
    // W34 — The Root Shallows
    SceneDef {
        beats: &[
            "Roots the size of rivers glow beneath the hull, running with \
             slow gold light, all of them going the same direction you \
             are. You are close. The water tastes faintly of orchards.",
        ],
        colors: &[],
        payout: pay(18),
    },
    // W35 — The Bloom Fields
    SceneDef {
        beats: &["Flowers on the water for miles, closed like fists — until \
             the bow touches the first rank and they open, row on row, \
             ahead of you, a wake in reverse. The Vessel arrives \
             everywhere here already announced."],
        colors: &[],
        payout: ScenePayout {
            provisions: 18,
            rumor: None,
            keepsake: Some("a bloom-field flower, pressed and still faintly warm"),
        },
    },
    // W36 — The Thorn Run
    SceneDef {
        beats: &[
            "The fast way in: a corridor of root-thorns, each the size of \
             a mast, close enough to read the grain. The water runs quick \
             and the margins run out.",
        ],
        colors: &[],
        payout: pay(5), // the run gives nothing; the ledger speaks
    },
    // W37 — The Roots of Light
    SceneDef {
        beats: &[
            "The Tree.",
            "After everything — the drowned parishes, the fair, the \
             silence, the dark and the dawn after it — the Tree, whole and \
             green and impossibly patient, roots wide as the harbor that \
             the roots themselves have grown into.",
            "Lines are thrown. Hands catch them. There are hands to catch \
             them: lit windows in the root-walls, smoke from galley fires, \
             a bell. The crossing is over. The arrival has just begun.",
        ],
        colors: &[],
        payout: pay(0),
    },
];

// ── Chapter-close beats (the gateways) ──────────────────────────────────────
// One authored beat per chapter, appended to its gateway waypoint's arrival
// scene (`play_arrival_scene`; the Tree's plays inside the finale assembly).
// The act's weekly rhythm, made a ceremony: each beat names what the chapter
// was and what the water ahead stops being.

/// The chapter-close beat for a chapter's gateway arrival.
pub fn chapter_close_beat(chapter: super::route::Chapter) -> &'static str {
    use super::route::Chapter;
    match chapter {
        Chapter::Shallows => {
            "At the Shallows Gate the pilot-lights end in a double row, like \
             a harbor mouth seen from the wrong side. Behind the ship: every \
             port that still remembers the old world's mornings. Ahead, the \
             charts stop agreeing with each other. The crew comes up on deck \
             without being called, and the Vessel passes the last buoy of \
             the water anyone calls home."
        }
        Chapter::DriftRoads => {
            "Drift's End is where the roads stop being roads. The wrecks and \
             way-stations of the Drift thin out behind; ahead the water is \
             black glass to the horizon, and the horizon is a guess. Someone \
             hangs a second lantern at the bow. It does not help, and nobody \
             takes it down."
        }
        Chapter::StarlessDeep => {
            "Deepgate is a door with no wall — two root-pillars standing in \
             open water, older than any chart aboard. Passing between them, \
             the silence of the Deep lets go all at once, the way a held \
             breath does. Far off, faint and green and impossible, there is \
             light in the water. The Roots. The crew does not cheer. It is \
             better than cheering."
        }
        Chapter::RootsOfLight => {
            "The last chapter closes the way it began: with the Tree filling \
             the sky. Every road sailed, every port made, every night stood \
             at the rail — all of it ends at this mooring. The crossing is \
             done; what was carried is ashore."
        }
    }
}

// ── The finale's closing beats (spec 7) ─────────────────────────────────────
// Appended to W37's authored beats by `take_finale_playback`: the rail
// lines come from the souls aboard, then (if names were carved) the
// memorial, then these two — the harbor, and the lamp.

/// The landfall of every ferry run, in place of the full finale.
pub const FERRY_LANDFALL: &str =
    "The Tree, whole and green, as patient as the first time. Lines are \
     thrown, and some of the hands that catch them came over on this deck. \
     Lit windows in the root-walls, smoke from galley fires, a bell. For \
     the people coming up from the hold, the arrival has just begun.";

/// The message of every landfall: who came ashore, and who still waits.
pub fn landfall_text(delivered: u32, colony: &super::colony::ColonyState) -> String {
    let behind = match colony.souls_remaining {
        0 => "No one is left in the dark behind you.".to_string(),
        n => format!("{} still wait in the dark behind you.", with_commas(n)),
    };
    format!(
        "{} souls step onto the living branch. The colony stands at {}. {behind}",
        with_commas(u64::from(delivered)),
        with_commas(colony.souls_delivered),
    )
}

/// The carved-names beat, present only on crossings that carried a loss.
pub fn finale_carved_beat(names: &[&str]) -> String {
    format!(
        "Before anyone goes ashore, the crew gathers at the rail where the \
         names are carved \u{2014} {} \u{2014} and reads them within sight \
         of the Tree. They crossed. The hull carried them the whole way.",
        names.join(", ")
    )
}

/// The Sister Verity, moored in the root-harbor. The act's one outward hook.
pub const FINALE_HARBOR: &str =
    "The Sister Verity lies alongside the root-quay, lamps banked, hull \
     scarred by her own crossing. Her mate waves the Vessel in to the mooring \
     beside her as if it had been held. \u{201c}The rest of you made it,\u{201d} \
     she calls across the water. \u{201c}Good. She said you would.\u{201d}";

/// The closing beat: a door in the root-wall, closed, with a lamp beside it.
pub const FINALE_LAMP: &str =
    "Up the quay, past the galley fires and the bell, there is a door in \
     the root-wall. It is closed. Beside it, a lamp is lit. Nobody says \
     anything about the door. The harbor has rooms; the rooms have doors; \
     one of them, later, is yours.";

// ── Known ports, passed by a ferry run ──────────────────────────────────────

pub const PORTS_PASSED_TITLE: &str = "Known Waters";

/// One page for all the known ports a ferry run called at by herself. It has
/// to fit a 40x16 terminal, so a long list is cut to its first and last port;
/// the log has every one.
pub fn ports_passed_beat(passed: &PortsPassed) -> String {
    let names: Vec<String> = passed
        .ports
        .iter()
        .map(|port| {
            let name = route::waypoint(*port).name;
            name.strip_prefix("The ")
                .map_or(name.to_string(), |rest| format!("the {rest}"))
        })
        .collect();
    let calls = match names.as_slice() {
        [first, .., last] if names.len() > 3 => format!(
            "She called at {} of them, from {first} to {last}, and the log \
             has every one.",
            names.len()
        ),
        _ => format!("She called at {}.", listed(&names)),
    };
    let mut told = vec![
        "She has made these ports before, and wakes nobody for them.".to_string(),
        calls,
    ];

    let provisions = |amount: f64| match amount.round() as u32 {
        0 => None,
        1 => Some("1 provision".to_string()),
        n => Some(format!("{n} provisions")),
    };
    if let Some(gain) = provisions(passed.provisions) {
        told.push(format!("The hold took on {gain}."));
    }
    let mut toll: Vec<String> = provisions(passed.toll).into_iter().collect();
    match passed.scars {
        0 => {}
        1 => toll.push("a scar on the hull".to_string()),
        n => toll.push(format!("{n} scars on the hull")),
    }
    if !toll.is_empty() {
        told.push(format!("The road took its toll: {}.", listed(&toll)));
    }
    match passed.rumors {
        0 => {}
        1 => told.push("The crew heard a rumor.".to_string()),
        n => told.push(format!("The crew heard {n} rumors.")),
    }
    match passed.keepsakes.len() {
        0 => {}
        1 | 2 => told.push(format!("Kept: {}.", listed(&passed.keepsakes))),
        n => told.push(format!("{n} keepsakes came aboard.")),
    }
    told.join(" ")
}

/// "a", "a and b", "a, b and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [most @ .., last] => format!("{} and {last}", most.join(", ")),
    }
}

// ── The era's epilogue (the Last Crossing, spec: "The Last Crossing Ends
// The Era") ─────────────────────────────────────────────────────────────
// Built by `ColonyState::take_era_end_playback` once the old world is
// empty: fixed beats around one conditioned account, closing on the door
// in the root-wall — ajar now, and not gone through. The tone is the
// Reckoning inverted: the numbers the era was spent against, read back
// one final time as an account settled.

pub const EPILOGUE_TITLE: &str = "The Last Crossing";

/// Opening beat: the gangway comes down for the last time.
pub const EPILOGUE_LANDFALL: &str =
    "The last souls come down the gangway and stand a moment on the living \
     branch, blinking in the lamplight, the way everyone does. Behind them \
     the water is empty all the way back into the dark. There is no one \
     left to wait for. For the first time since the burn, the ferryman has \
     nowhere to be.";

/// The settled account — the era's own numbers, read back once.
pub fn epilogue_account_beat(
    delivered: u64,
    taken: u64,
    crossings: u32,
    days_at_sea: u64,
    districts: usize,
) -> String {
    format!(
        "The Charthouse keeps the whole account now, in one ledger, closed: \
         {} souls carried across, in {} crossings, over {} days at sea. \
         {} the dark took, and their names are not in any book \u{2014} \
         which is why the colony keeps every lamp lit. {} districts stand \
         where there was bare branch. Population: everyone who made it.",
        with_commas(delivered),
        crossings,
        with_commas(days_at_sea),
        with_commas(taken),
        districts
    )
}

/// The ship at rest — the quiet the whole era earned.
pub const EPILOGUE_SHIP_AT_REST: &str =
    "The Vessel lies at her mooring with her hold swept and her drive \
     cold, and it is strange to see her still. The Loom that became her \
     hull has carried a world across the dark and has nothing further to \
     prove. The yards stand open and unhurried. Somewhere aft, someone is \
     singing the Psalm's crossing-song, slowly, the way you sing a thing \
     that is finished.";

/// Sister Verity, waiting where she said she would be.
pub const EPILOGUE_VERITY: &str =
    "Sister Verity is not at her mooring. She is up the quay, past the \
     galley fires and the bell, standing by the door in the root-wall \
     with her hands folded, as if she had been told a time and arrived \
     early. \u{201c}All of them, then,\u{201d} she says. It is not a \
     question. She steps aside.";

/// The closing beat: the finale's door, reprised — ajar now.
pub const EPILOGUE_DOOR_AJAR: &str =
    "The door in the root-wall is ajar. The lamp beside it is lit, the \
     same lamp as always, and through the gap there is a light that is \
     not lamplight and a sound that might be water, or might be leaves. \
     Nobody goes through tonight. The harbor is warm, the rooms are full, \
     and the door will still be ajar in the morning. It waits the way the \
     signal once waited: patiently, and for you.";

/// Thousands-separated, the incremental idiom.
pub fn with_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::new();
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vessel::route::{Feature, WAYPOINTS};

    #[test]
    fn every_waypoint_has_an_authored_scene() {
        assert_eq!(SCENES.len(), WAYPOINTS.len());
        for (i, scene) in SCENES.iter().enumerate() {
            assert!(!scene.beats.is_empty(), "waypoint {i} has no beats");
            for beat in scene.beats {
                assert!(!beat.is_empty());
            }
        }
    }

    #[test]
    fn payouts_follow_the_economy_table_shape() {
        for w in &WAYPOINTS {
            let payout = scene_def(w.id).payout;
            if w.has_feature(Feature::WayStation) {
                assert!(
                    payout.provisions >= 22,
                    "{} is a way-station and should provision well",
                    w.name
                );
            }
            if w.has_feature(Feature::RestStop) {
                assert!(
                    payout.provisions >= 15,
                    "{} is a rest stop and should provision",
                    w.name
                );
            }
            assert!(payout.provisions <= 30, "{} over-provisions", w.name);
        }
    }

    #[test]
    fn threat_waypoints_give_nearly_nothing() {
        // The reef (W9) and the thorn run (W36): the ledger speaks, not
        // the pantry.
        for id in [9u16, 36] {
            assert!(scene_def(WaypointId(id)).payout.provisions <= 5);
        }
    }

    #[test]
    fn recovery_scenes_exist_for_all_chapters() {
        for chapter in [
            Chapter::Shallows,
            Chapter::DriftRoads,
            Chapter::StarlessDeep,
            Chapter::RootsOfLight,
        ] {
            let (title, body) = recovery_scene(chapter);
            assert!(!title.is_empty() && !body.is_empty());
        }
    }

    #[test]
    fn keepsakes_are_authored_and_bounded() {
        let count = SCENES
            .iter()
            .filter(|s| s.payout.keepsake.is_some())
            .count();
        assert!((5..=12).contains(&count), "got {count} keepsakes");
    }

    #[test]
    fn the_landfall_message_counts_in_thousands_and_down_to_no_one() {
        let mut colony = crate::vessel::colony::ColonyState::found("c".to_string());
        colony.souls_delivered = 30_810;
        colony.souls_remaining = 47_166;
        assert_eq!(
            landfall_text(1238, &colony),
            "1,238 souls step onto the living branch. The colony stands at 30,810. \
             47,166 still wait in the dark behind you."
        );
        colony.souls_remaining = 0;
        assert!(landfall_text(1, &colony).ends_with("No one is left in the dark behind you."));
    }
}
