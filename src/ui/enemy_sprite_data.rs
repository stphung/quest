//! Enemy sprite data: half-block pixel sprites, and the tables that choose an
//! archetype from an enemy's name and zone.
//!
//! Pure data — no rendering logic, no frame access.

use super::enemy_sprites::{PixelSprite, SpriteArchetype};

// ── Boss Crown Patterns ─────────────────────────────────────────────

pub const BOSS_CROWN: &str = "--- \u{2605} ---";
pub const ZONE_BOSS_CROWN: &str = "=== \u{2605} ===";

// ── Pixel Sprite Definitions ─────────────────────────────────────────

// HUMANOID: Armored warrior. Crested helm, broad pauldrons, weapon-arm raised, two legs.
// 16 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_HUMANOID: PixelSprite = PixelSprite {
    rows: &[
        "....HDDDDH......",
        "...DBBBBBBD.....",
        "...DBEEBBBD.....",
        "...DBBBBSBD.....",
        "....DDDDDD......",
        "..HDBBBBBDDH....",
        ".DBBBBBBBBBBBD..",
        "HDBSBBBBBBBBSDH.",
        ".DBBBBBBBBBBD...",
        ".DBSBBBBBBSBD...",
        "..DBBHBBHBBD....",
        "..DBBBBBBBD.....",
        "..DBBD.DBBD.....",
        "..DBBD.DBBD.....",
        "..DBSD.DBSD.....",
        "..DBBD.DBBD.....",
        "..DSSD.DSSD.....",
        "..DDDD.DDDD.....",
    ],
};

// INSECT: Bug with antennae, segmented oval body, 3 pairs of jointed legs, compound eyes.
// 18 pixels wide, 16 pixels tall → 8 cell rows
pub const PIXEL_INSECT: PixelSprite = PixelSprite {
    rows: &[
        "D.....D....D.....D",
        "..D..D......D..D..",
        "....DBBBBBBBBD....",
        "....DEEBBBEEBD....",
        "....DBBBBBBBD.....",
        ".DBBBBBBBBBBBBBD..",
        "DBBHBBBBBBBBBBHBD.",
        "DBSSBBBBBBBBSSBD..",
        "DBBBBBBBBBBBBBBBD.",
        ".DBD.DBBBBBBD.DBD.",
        ".BD..DBBBBBD...DB.",
        ".D...DBBBBD.....D.",
        "....DBBBBBBD......",
        "....DBBSSBD.......",
        "....DBBBBD........",
        "....DDDDD.........",
    ],
};

// QUADRUPED: Four-legged beast. Profile view, prominent head, muscular barrel body, four legs.
// 18 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_QUADRUPED: PixelSprite = PixelSprite {
    rows: &[
        ".DBD.......DBD....",
        ".DBBD.....DBSD....",
        "..DBBBBBBBBBD.....",
        "..DBEBBBBEBBD.....",
        "..DBBBBBBBBBD.....",
        "..DBHBBBBHBBD.....",
        "..DBBBBBBBBBD.....",
        ".DBBSSBBBBSSBD....",
        ".DBBBBBBBBBSBD....",
        ".DBBBBBBBBBBD.....",
        "..DBBBBBBBBD......",
        "..DBD...DBBD......",
        ".DBD....DSBD......",
        ".DBD....DBBD......",
        ".DSD....DSSD......",
        ".DDD....DDDD......",
        "..................",
        "..................",
    ],
};

// SERPENT: Cobra strike pose, flared hood, S-curve body with scale pattern.
// 16 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_SERPENT: PixelSprite = PixelSprite {
    rows: &[
        "....HDDDDH......",
        "...DBBBBBBBD....",
        "..DBBBBBBBBBD...",
        ".DBBEBBBBEBBD...",
        "..DBBBBBBBBD....",
        "...DBBEBBD......",
        "....DBBBD.......",
        ".....DBBD.......",
        "..DBBBBD........",
        ".DBSBBBD........",
        ".DBBBBD.........",
        "......DBBBBD....",
        ".....DBSBBBD....",
        "......DBBBD.....",
        "..DBBBD.........",
        "...DBBBD........",
        "....DBSD........",
        ".....HDD........",
    ],
};

// AVIAN: Front-facing raptor. Wide M-wingspan, hooked beak, layered feathers, spread talons.
// 20 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_AVIAN: PixelSprite = PixelSprite {
    rows: &[
        "........DDDDD.......",
        ".......DBBBBBD......",
        ".......DBEBBBD......",
        ".......DBHBBD.......",
        "....DDDDBBBBDDDD....",
        "..DHBBBBBBBBBBBHBD..",
        ".DBBSSBBBBBBBBSSBBHD",
        "DBBBBBBBBBBBBBBBBBD.",
        ".DBBSSBBBBBBBBSSBD..",
        "...DDDBBBBBBBBDDD...",
        "......DBBBBBBD......",
        "......DBBBSSBD......",
        ".......DBBBD........",
        "......DBBD.DBD......",
        ".....DBD....DBD.....",
        "....DBHD....DBHD....",
        "...DBBD......DBBD...",
        "...DDD........DDD...",
    ],
};

// ELEMENTAL: Amorphous energy entity. H core, irregular spiked outline, E accent sparks, asymmetric.
// 18 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_ELEMENTAL: PixelSprite = PixelSprite {
    rows: &[
        "....H......H......",
        "...DHHBD...H......",
        "..DBHHHBBD........",
        ".DBHHHHHBBD.H.....",
        ".DBHHEEHBBBD......",
        "DBHHHEEBBBBD......",
        "DBBBHHHBBBBD......",
        ".DBBHBBBSBD.......",
        ".DBBBBBHSBD.......",
        "..DBBBSBBD........",
        "..DBBBBBBD.H......",
        "...DBHBBD.........",
        "...DBBSBD.........",
        "....DBBBD.........",
        "....DBHD..........",
        "...DBD.H..........",
        "..DD..............",
        "..................",
    ],
};

// TITAN: Enormous armored colossus. Tiny head, massive pauldrons, thick barrel torso, column legs.
// 20 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_TITAN: PixelSprite = PixelSprite {
    rows: &[
        "......HDDDDH........",
        "......DBBBBD........",
        "......DBEEBD........",
        "......DBBSBD........",
        "..HDDDDBBBBDDDDH....",
        "..DBBHBBBBBBHBBBD...",
        ".DBBBBBBBBBBBBBSBD..",
        ".DBBHBBBBBBBBHBBBD..",
        ".DBSBBHHBBBBBBBSBD..",
        ".DBBSBBBBBBBBSBBBD..",
        ".DBBBBBBHBBBBBSBD...",
        "..DBBBBBBBBBBBBD....",
        "...DBBBD..DBBBD.....",
        "...DBSBD..DBSBD.....",
        "...DBBBD..DBBBD.....",
        "...DBBBD..DBBBD.....",
        "...DSSSD..DSSSD.....",
        "...DDDDD..DDDDD.....",
    ],
};

// HORROR: Asymmetric eldritch abomination. Scattered E eyes, irregular tentacles, mottled body.
// 20 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_HORROR: PixelSprite = PixelSprite {
    rows: &[
        "..E.........E.......",
        "..D....E............",
        "....DDDDDDDDDD......",
        "...DBBBSBBEBBD......",
        "..DBHSBBBSBBBBBD....",
        "..DBEBBBSBBHBBBD....",
        ".DBBBHBBBBSBBBBBBD..",
        ".DBBSBBEBBBBBSBD.DD.",
        ".DBBBBBSBBHBBBBD....",
        "..DBBEBBBBBBBSBD....",
        "..DBBBSBBHBBBD......",
        "...DDDDDDDDDD.......",
        "....DBBBD...........",
        "...DBBD.DD..........",
        "...DBD..D...........",
        "....DD..D...........",
        "....D...............",
        "................E...",
    ],
};

// UNDEAD: Skeletal warrior. Hollow eyes, exposed ribs, bony arms, leg bones.
// 16 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_UNDEAD: PixelSprite = PixelSprite {
    rows: &[
        "....HDDDDH......",
        "...DBBEBBD......",
        "...DBEEBBD......",
        "....DDDDD.......",
        "...DBSBSBD......",
        "..HDBBBBBBDH....",
        "..DSBSDBSBD.....",
        "..DBBBBBBBD.....",
        "...DDDDDDD......",
        "..DBBBD.DBD.....",
        "..DBBD..DBD.....",
        "..DBBD..DBD.....",
        "...DDD..DDD.....",
        "..DBD....DBD....",
        ".DBBD....DBBD...",
        ".DBSD....DSBD...",
        "..DDD....DDD....",
        "................",
    ],
};

// PLANT: Aggressive flora. Leafy canopy, thorned vines, root legs.
// 16 pixels wide, 18 pixels tall → 9 cell rows
pub const PIXEL_PLANT: PixelSprite = PixelSprite {
    rows: &[
        "...HBHBHBHB.....",
        "..HBBBBBBBBD....",
        "..DBEBEBBBD.....",
        "..DBBBBBBBD.....",
        ".DBHBBBBBBBD....",
        "DBBBBBBBBBBBD...",
        "DBSBBBHBBSBBBD..",
        "DBBBBBBBBBBBD...",
        ".DBBHBBHBBBD....",
        "..DBBBBBBBD.....",
        "DBBBBBBBBBBBBBD.",
        "DBBSBBBBSBBBBBD.",
        ".DSBBBBBBBSBD...",
        "..DDBBBBBBDD....",
        "...DBBBBBBD.....",
        "..DBSD.DBSD.....",
        ".DBBBD.DBBBD....",
        "DDSSD...DSSDD...",
    ],
};

// AQUATIC: Sea creature. Streamlined torpedo body, fin ridges, deep-water coloring.
// 18 pixels wide, 16 pixels tall → 8 cell rows
pub const PIXEL_AQUATIC: PixelSprite = PixelSprite {
    rows: &[
        "..DBBBBBBBBBBBBBD.",
        ".DEBBBBBBBBBBBBBED",
        "DBSBBBBBBBBBBBBSBD",
        "DEBBBBBBBBBBBBBBBD",
        "DBSSBBBBBBBBBBBSBD",
        ".DBBBBBBBBBBBBBBD.",
        "DBBSBBBBBBBBSBBD..",
        ".DBBBBBBBBBBBBD...",
        "DBBSSBBBBBBSSBD...",
        ".DBBBBBBBBBBBBD...",
        "..DBBBBBBBBBBD....",
        "DBBBBBBBBBBBBBBBD.",
        ".DSBBBBBBBBBSBBD..",
        "..DBBBBBBBBBBD....",
        "...DBBBBBBBBBD....",
        "....DHBBBBBHD.....",
    ],
};

// ── Zone Suffix-to-Archetype Mapping ────────────────────────────────

/// Returns the sprite archetype for a zone enemy suffix, or `None` when the
/// zone has no enemies with that suffix.
pub fn archetype_for_suffix(zone_id: u32, suffix: &str) -> Option<SpriteArchetype> {
    let s = suffix.to_lowercase();
    match zone_id {
        1 => match s.as_str() {
            "beetle" | "wasp" | "mantis" => Some(SpriteArchetype::Insect),
            "rabbit" | "boar" | "hare" | "toad" => Some(SpriteArchetype::Quadruped),
            "serpent" => Some(SpriteArchetype::Serpent),
            "grub" => Some(SpriteArchetype::Insect),
            "sprout" => Some(SpriteArchetype::Plant),
            _ => None,
        },
        2 => match s.as_str() {
            "wolf" | "lynx" => Some(SpriteArchetype::Quadruped),
            "spider" | "moth" => Some(SpriteArchetype::Insect),
            "bat" => Some(SpriteArchetype::Avian),
            "treant" => Some(SpriteArchetype::Titan),
            "wisp" => Some(SpriteArchetype::Elemental),
            "hollow" => Some(SpriteArchetype::Horror),
            "shambler" => Some(SpriteArchetype::Plant),
            "wretch" => Some(SpriteArchetype::Humanoid),
            _ => None,
        },
        3 => match s.as_str() {
            "goat" | "ram" => Some(SpriteArchetype::Quadruped),
            "eagle" | "condor" => Some(SpriteArchetype::Avian),
            "golem" | "yeti" | "troll" | "gargoyle" => Some(SpriteArchetype::Titan),
            "harpy" | "bandit" => Some(SpriteArchetype::Humanoid),
            _ => None,
        },
        4 => match s.as_str() {
            "skeleton" | "mummy" | "revenant" | "lich" => Some(SpriteArchetype::Undead),
            "spirit" => Some(SpriteArchetype::Elemental),
            "gargoyle" => Some(SpriteArchetype::Titan),
            "specter" => Some(SpriteArchetype::Horror),
            "shade" => Some(SpriteArchetype::Horror),
            "cultist" => Some(SpriteArchetype::Humanoid),
            "apparition" => Some(SpriteArchetype::Elemental),
            _ => None,
        },
        5 => match s.as_str() {
            "salamander" | "cinderwyrm" => Some(SpriteArchetype::Serpent),
            "phoenix" | "drake" => Some(SpriteArchetype::Avian),
            "imp" | "ashborn" => Some(SpriteArchetype::Humanoid),
            "elemental" | "magmite" => Some(SpriteArchetype::Elemental),
            "hellhound" => Some(SpriteArchetype::Quadruped),
            "infernal" => Some(SpriteArchetype::Horror),
            _ => None,
        },
        6 => match s.as_str() {
            "mammoth" | "glacial" => Some(SpriteArchetype::Titan),
            "wendigo" | "wraith" => Some(SpriteArchetype::Horror),
            "bear" | "moose" => Some(SpriteArchetype::Quadruped),
            "wyrm" => Some(SpriteArchetype::Serpent),
            "banshee" => Some(SpriteArchetype::Elemental),
            "imp" => Some(SpriteArchetype::Humanoid),
            "revenant" => Some(SpriteArchetype::Undead),
            _ => None,
        },
        7 => match s.as_str() {
            "construct" | "golem" | "sentinel" => Some(SpriteArchetype::Titan),
            "guardian" => Some(SpriteArchetype::Humanoid),
            "sprite" | "shard" | "prism" => Some(SpriteArchetype::Elemental),
            "watcher" | "echo" => Some(SpriteArchetype::Horror),
            "crawler" => Some(SpriteArchetype::Insect),
            _ => None,
        },
        8 => match s.as_str() {
            "kraken" => Some(SpriteArchetype::Horror),
            "shark" | "ray" | "lurker" => Some(SpriteArchetype::Aquatic),
            "naga" => Some(SpriteArchetype::Serpent),
            "leviathan" => Some(SpriteArchetype::Titan),
            "siren" => Some(SpriteArchetype::Humanoid),
            "eel" | "hydra" => Some(SpriteArchetype::Serpent),
            "drowned" => Some(SpriteArchetype::Undead),
            _ => None,
        },
        9 => match s.as_str() {
            "griffin" | "roc" | "wyvern" | "pegasus" | "stormhawk" => Some(SpriteArchetype::Avian),
            "djinn" | "sylph" | "zephyr" => Some(SpriteArchetype::Elemental),
            "manticore" => Some(SpriteArchetype::Quadruped),
            "cloudwalker" => Some(SpriteArchetype::Humanoid),
            _ => None,
        },
        10 => match s.as_str() {
            "titan" | "colossus" | "juggernaut" | "breaker" => Some(SpriteArchetype::Titan),
            "lord" | "king" | "champion" | "warlord" | "stormknight" => {
                Some(SpriteArchetype::Humanoid)
            }
            "thunderborn" => Some(SpriteArchetype::Elemental),
            _ => None,
        },
        11 => match s.as_str() {
            "beast" => Some(SpriteArchetype::Quadruped),
            "horror" | "terror" | "abomination" | "rift" | "amalgam" => {
                Some(SpriteArchetype::Horror)
            }
            "fiend" => Some(SpriteArchetype::Humanoid),
            "monster" => Some(SpriteArchetype::Titan),
            "void" => Some(SpriteArchetype::Elemental),
            "remnant" => Some(SpriteArchetype::Undead),
            _ => None,
        },
        12 => match s.as_str() {
            "stalker" => Some(SpriteArchetype::Fractured),
            "hound" => Some(SpriteArchetype::Molten),
            "ram" => Some(SpriteArchetype::Quadruped),
            "brute" => Some(SpriteArchetype::Titan),
            "crawler" => Some(SpriteArchetype::Insect),
            _ => None,
        },
        13 => match s.as_str() {
            "maw" => Some(SpriteArchetype::Molten),
            "knight" => Some(SpriteArchetype::Humanoid),
            "colossus" => Some(SpriteArchetype::Titan),
            "warden" => Some(SpriteArchetype::Humanoid),
            "fiend" => Some(SpriteArchetype::Fractured),
            _ => None,
        },
        14 => match s.as_str() {
            "breaker" => Some(SpriteArchetype::Fractured),
            "cantor" => Some(SpriteArchetype::Humanoid),
            "regent" => Some(SpriteArchetype::Regal),
            "tyrant" => Some(SpriteArchetype::Titan),
            "revenant" => Some(SpriteArchetype::Molten),
            _ => None,
        },
        15 => match s.as_str() {
            "hound" => Some(SpriteArchetype::Quadruped),
            "jackal" => Some(SpriteArchetype::Mirrored),
            "widow" => Some(SpriteArchetype::Insect),
            "watcher" => Some(SpriteArchetype::Crystalline),
            "echo" => Some(SpriteArchetype::Crystalline),
            _ => None,
        },
        16 => match s.as_str() {
            "serpent" => Some(SpriteArchetype::Serpent),
            "marshal" => Some(SpriteArchetype::Mirrored),
            "repeater" => Some(SpriteArchetype::Crystalline),
            "sentinel" => Some(SpriteArchetype::Crystalline),
            "engine" => Some(SpriteArchetype::Titan),
            _ => None,
        },
        17 => match s.as_str() {
            "wraith" => Some(SpriteArchetype::Mirrored),
            "king" => Some(SpriteArchetype::Regal),
            "titan" => Some(SpriteArchetype::Titan),
            "chorus" => Some(SpriteArchetype::Crystalline),
            "herald" => Some(SpriteArchetype::Humanoid),
            _ => None,
        },
        18 => match s.as_str() {
            "wing" => Some(SpriteArchetype::Avian),
            "revenant" => Some(SpriteArchetype::Undead),
            "forger" => Some(SpriteArchetype::Humanoid),
            "giant" => Some(SpriteArchetype::Titan),
            "shade" => Some(SpriteArchetype::Abyssal),
            _ => None,
        },
        19 => match s.as_str() {
            "warden" => Some(SpriteArchetype::Humanoid),
            "behemoth" => Some(SpriteArchetype::Titan),
            "herd" => Some(SpriteArchetype::Quadruped),
            "devourer" => Some(SpriteArchetype::Devouring),
            "judge" => Some(SpriteArchetype::Abyssal),
            _ => None,
        },
        20 => match s.as_str() {
            "hunger" => Some(SpriteArchetype::Devouring),
            "colossus" => Some(SpriteArchetype::Titan),
            "choir" => Some(SpriteArchetype::Abyssal),
            "crawler" => Some(SpriteArchetype::Devouring),
            "remnant" => Some(SpriteArchetype::Undead),
            _ => None,
        },
        21 => match s.as_str() {
            "sentinel" => Some(SpriteArchetype::Regal),
            "warden" => Some(SpriteArchetype::Regal),
            "knight" => Some(SpriteArchetype::Automaton),
            "colossus" => Some(SpriteArchetype::Titan),
            "procession" => Some(SpriteArchetype::Regal),
            _ => None,
        },
        22 => match s.as_str() {
            "wraith" => Some(SpriteArchetype::Spectral),
            "censor" => Some(SpriteArchetype::Automaton),
            "construct" => Some(SpriteArchetype::Automaton),
            "eater" => Some(SpriteArchetype::Horror),
            "archivist" => Some(SpriteArchetype::Regal),
            _ => None,
        },
        23 => match s.as_str() {
            "warden" => Some(SpriteArchetype::Regal),
            "chancellor" => Some(SpriteArchetype::Regal),
            "guardian" => Some(SpriteArchetype::Automaton),
            "absence" => Some(SpriteArchetype::Horror),
            "sovereign" => Some(SpriteArchetype::Regal),
            _ => None,
        },
        24 => match s.as_str() {
            "wanderer" => Some(SpriteArchetype::Spectral),
            "phantom" => Some(SpriteArchetype::Spectral),
            "leviathan" => Some(SpriteArchetype::Titan),
            "depthless" => Some(SpriteArchetype::Resonant),
            "mother" => Some(SpriteArchetype::Horror),
            _ => None,
        },
        25 => match s.as_str() {
            "hound" => Some(SpriteArchetype::Quadruped),
            "dissonant" => Some(SpriteArchetype::Resonant),
            "resonant" => Some(SpriteArchetype::Resonant),
            "warden" => Some(SpriteArchetype::Humanoid),
            "chorus" => Some(SpriteArchetype::Spectral),
            _ => None,
        },
        26 => match s.as_str() {
            "stalker" => Some(SpriteArchetype::Spectral),
            "undefined" => Some(SpriteArchetype::Resonant),
            "bloom" => Some(SpriteArchetype::Elemental),
            "flickerer" => Some(SpriteArchetype::Spectral),
            "voice" => Some(SpriteArchetype::Resonant),
            _ => None,
        },
        27 => match s.as_str() {
            "creeper" => Some(SpriteArchetype::Primordial),
            "horror" => Some(SpriteArchetype::Horror),
            "warden" => Some(SpriteArchetype::Humanoid),
            "rupture" => Some(SpriteArchetype::Primordial),
            "root" => Some(SpriteArchetype::Primordial),
            _ => None,
        },
        28 => match s.as_str() {
            "echo" => Some(SpriteArchetype::Fossilized),
            "dweller" => Some(SpriteArchetype::Primordial),
            "noise" => Some(SpriteArchetype::Spectral),
            "once-slain" => Some(SpriteArchetype::Fossilized),
            "reverberation" => Some(SpriteArchetype::Primordial),
            _ => None,
        },
        29 => match s.as_str() {
            "walker" => Some(SpriteArchetype::Fossilized),
            "muted" => Some(SpriteArchetype::Primordial),
            "beast" => Some(SpriteArchetype::Quadruped),
            "frequency" => Some(SpriteArchetype::Spectral),
            "warden" => Some(SpriteArchetype::Humanoid),
            _ => None,
        },
        30 => match s.as_str() {
            "guardian" => Some(SpriteArchetype::Primordial),
            "titan" => Some(SpriteArchetype::Titan),
            "unbroken" => Some(SpriteArchetype::Fossilized),
            "heart" => Some(SpriteArchetype::Primordial),
            "final" => Some(SpriteArchetype::Primordial),
            _ => None,
        },
        31..=34 => match s.as_str() {
            "weaver" | "spinner" => Some(SpriteArchetype::Insect),
            "threader" => Some(SpriteArchetype::Serpent),
            "bobbin" | "shuttle" => Some(SpriteArchetype::Automaton),
            _ => None,
        },
        35..=38 => match s.as_str() {
            "loomguard" => Some(SpriteArchetype::Titan),
            "weftwalker" => Some(SpriteArchetype::Spectral),
            "patternborn" => Some(SpriteArchetype::Crystalline),
            "fabricant" => Some(SpriteArchetype::Automaton),
            "threadseeker" => Some(SpriteArchetype::Insect),
            _ => None,
        },
        39..=42 => match s.as_str() {
            "unmaker" => Some(SpriteArchetype::Devouring),
            "raveler" => Some(SpriteArchetype::Fractured),
            "tanglefoe" => Some(SpriteArchetype::Horror),
            "knotter" => Some(SpriteArchetype::Serpent),
            "splicer" => Some(SpriteArchetype::Insect),
            _ => None,
        },
        43..=46 => match s.as_str() {
            "architect" => Some(SpriteArchetype::Regal),
            "designer" => Some(SpriteArchetype::Mirrored),
            "schemer" | "crafter" => Some(SpriteArchetype::Humanoid),
            "artificer" => Some(SpriteArchetype::Automaton),
            _ => None,
        },
        47..=50 => match s.as_str() {
            "worldweaver" => Some(SpriteArchetype::Primordial),
            "realityborn" => Some(SpriteArchetype::Resonant),
            "originkeeper" => Some(SpriteArchetype::Regal),
            "threadmaster" => Some(SpriteArchetype::Insect),
            "loombinder" => Some(SpriteArchetype::Abyssal),
            _ => None,
        },
        _ => None,
    }
}

/// Returns the default archetype for a zone (used when suffix doesn't match).
pub fn zone_default_archetype(zone_id: u32) -> SpriteArchetype {
    match zone_id {
        1 | 2 | 6 => SpriteArchetype::Quadruped,
        3 => SpriteArchetype::Titan,
        4 | 10 => SpriteArchetype::Humanoid,
        5 | 7 => SpriteArchetype::Elemental,
        8 => SpriteArchetype::Serpent,
        9 => SpriteArchetype::Avian,
        11 => SpriteArchetype::Horror,
        12..=14 => SpriteArchetype::Fractured, // Ch.1 Red Fault
        15..=17 => SpriteArchetype::Crystalline, // Ch.2 Mirror Scar
        18..=20 => SpriteArchetype::Abyssal,   // Ch.3 Black Mouth
        21..=23 => SpriteArchetype::Regal,     // Ch.4 Hollow Throne
        24..=26 => SpriteArchetype::Spectral,  // Ch.5 Wailing Reach
        27..=30 => SpriteArchetype::Primordial, // Ch.6 Origin Wound
        31..=34 => SpriteArchetype::Insect,    // Thread Wilds
        35..=38 => SpriteArchetype::Automaton, // Woven Frontier
        39..=42 => SpriteArchetype::Fractured, // The Unraveling
        43..=46 => SpriteArchetype::Regal,     // Grand Design
        47..=50 => SpriteArchetype::Primordial, // Origin Thread
        _ => SpriteArchetype::Quadruped,
    }
}

/// Archetype matching for dungeon enemies with generic names (Orc, Troll, etc.)
pub fn dungeon_generic_archetype(suffix: &str) -> Option<SpriteArchetype> {
    match suffix.to_lowercase().as_str() {
        "orc" => Some(SpriteArchetype::Humanoid),
        "troll" => Some(SpriteArchetype::Titan),
        "drake" => Some(SpriteArchetype::Avian),
        "crusher" => Some(SpriteArchetype::Titan),
        "beast" | "fiend" => Some(SpriteArchetype::Quadruped),
        "horror" | "terror" => Some(SpriteArchetype::Horror),
        "render" | "maw" => Some(SpriteArchetype::Horror),
        _ => None,
    }
}

/// Archetype matching for boss enemies using keyword matching on the boss name.
pub fn boss_name_archetype(boss_name: &str) -> Option<SpriteArchetype> {
    let name = boss_name.to_lowercase();
    // Short keywords must be whole words: "Fray Hunter" is not a ray.
    let has_word = |word: &str| name.split_whitespace().any(|w| w == word);
    // Check specific creature keywords first (before generic title keywords)
    if name.contains("spider") || name.contains("sporeling") || name.contains("arachne") {
        Some(SpriteArchetype::Insect)
    } else if name.contains("wolf") || name.contains("bear") || name.contains("beast") {
        Some(SpriteArchetype::Quadruped)
    } else if name.contains("treant")
        || name.contains("giant")
        || name.contains("golem")
        || name.contains("colossus")
        || name.contains("titan")
        || name.contains("mammoth")
        || name.contains("leviathan")
        || name.contains("behemoth")
    {
        Some(SpriteArchetype::Titan)
    } else if name.contains("wyrm")
        || name.contains("serpent")
        || name.contains("naga")
        || name.contains("salamander")
    {
        Some(SpriteArchetype::Serpent)
    } else if name.contains("revenant") || name.contains("lich") || name.contains("mummy") {
        Some(SpriteArchetype::Undead)
    } else if name.contains("shark") || name.contains("lurker") || has_word("ray") {
        Some(SpriteArchetype::Aquatic)
    } else if name.contains("shambler") || name.contains("sprout") {
        Some(SpriteArchetype::Plant)
    } else if name.contains("horror")
        || name.contains("wraith")
        || name.contains("specter")
        || name.contains("kraken")
        || name.contains("avatar")
        || name.contains("frozen one")
        || name.contains("drowned")
        || name.contains("broodmother")
    {
        Some(SpriteArchetype::Horror)
    } else if name.contains("drake")
        || name.contains("phoenix")
        || name.contains("harpy")
        || has_word("roc")
    {
        Some(SpriteArchetype::Avian)
    } else if name.contains("elemental")
        || name.contains("wisp")
        || name.contains("sprite")
        || name.contains("storm")
        || name.contains("tempest")
        || name.contains("incarnate")
    {
        Some(SpriteArchetype::Elemental)
    } else if name.contains("skeleton")
        || name.contains("king")
        || name.contains("lord")
        || name.contains("queen")
        || name.contains("chief")
        || name.contains("warlord")
        || name.contains("commander")
        || name.contains("warden")
        || name.contains("admiral")
        || name.contains("knight")
        || name.contains("guardian")
        || name.contains("matriarch")
        || name.contains("sentinel")
    {
        Some(SpriteArchetype::Humanoid)
    } else {
        None
    }
}
