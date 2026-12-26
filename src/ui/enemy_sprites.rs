//! Enemy sprite rendering: struct definitions, archetype enum, color palettes,
//! and sprite selection logic.
//!
//! The pixel art and the suffix mapping tables live in `enemy_sprite_data`.

use ratatui::style::Color;

use crate::core::game_state::GameState;
use crate::zones::get_zone;

pub use super::enemy_sprite_data::*;
use super::fracture_sprites_1::*;
use super::fracture_sprites_2::*;

pub struct PixelSprite {
    pub rows: &'static [&'static str],
}

// ── Sprite Archetype Enum ───────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpriteArchetype {
    Insect,
    Quadruped,
    Serpent,
    Humanoid,
    Avian,
    Elemental,
    Titan,
    Horror,
    Undead,
    Aquatic,
    Plant,
    Fractured,
    Molten,
    Crystalline,
    Mirrored,
    Abyssal,
    Devouring,
    Regal,
    Automaton,
    Spectral,
    Resonant,
    Primordial,
    Fossilized,
}

impl SpriteArchetype {
    pub fn pixel_sprite(&self) -> &'static PixelSprite {
        match self {
            SpriteArchetype::Insect => &PIXEL_INSECT,
            SpriteArchetype::Quadruped => &PIXEL_QUADRUPED,
            SpriteArchetype::Serpent => &PIXEL_SERPENT,
            SpriteArchetype::Humanoid => &PIXEL_HUMANOID,
            SpriteArchetype::Avian => &PIXEL_AVIAN,
            SpriteArchetype::Elemental => &PIXEL_ELEMENTAL,
            SpriteArchetype::Titan => &PIXEL_TITAN,
            SpriteArchetype::Horror => &PIXEL_HORROR,
            SpriteArchetype::Undead => &PIXEL_UNDEAD,
            SpriteArchetype::Aquatic => &PIXEL_AQUATIC,
            SpriteArchetype::Plant => &PIXEL_PLANT,
            SpriteArchetype::Fractured => &PIXEL_FRACTURED,
            SpriteArchetype::Molten => &PIXEL_MOLTEN,
            SpriteArchetype::Crystalline => &PIXEL_CRYSTALLINE,
            SpriteArchetype::Mirrored => &PIXEL_MIRRORED,
            SpriteArchetype::Abyssal => &PIXEL_ABYSSAL,
            SpriteArchetype::Devouring => &PIXEL_DEVOURING,
            SpriteArchetype::Regal => &PIXEL_REGAL,
            SpriteArchetype::Automaton => &PIXEL_AUTOMATON,
            SpriteArchetype::Spectral => &PIXEL_SPECTRAL,
            SpriteArchetype::Resonant => &PIXEL_RESONANT,
            SpriteArchetype::Primordial => &PIXEL_PRIMORDIAL,
            SpriteArchetype::Fossilized => &PIXEL_FOSSILIZED,
        }
    }
}

// ── Enemy Tier Enum ─────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnemyTier {
    Normal,
    DungeonElite,
    SubzoneBoss,
    DungeonBoss,
    ZoneBoss,
}

/// Detects the enemy tier from the current game state.
pub fn detect_enemy_tier(game_state: &GameState) -> EnemyTier {
    let enemy = match &game_state.combat_state.current_enemy {
        Some(e) => e,
        None => return EnemyTier::Normal,
    };

    let in_dungeon = game_state.active_dungeon.is_some();

    if in_dungeon {
        if enemy.name.starts_with("Boss ") {
            return EnemyTier::DungeonBoss;
        }
        if enemy.name.starts_with("Elite ") {
            return EnemyTier::DungeonElite;
        }
        return EnemyTier::Normal;
    }

    if game_state.zone_progression.fighting_boss {
        // Check if this is the zone boss (final subzone) or a subzone boss
        let zone_id = game_state.zone_progression.current_zone_id;
        let subzone_id = game_state.zone_progression.current_subzone_id;
        if let Some(zone) = get_zone(zone_id) {
            let is_final_subzone = subzone_id == zone.subzones.len() as u32;
            if is_final_subzone {
                return EnemyTier::ZoneBoss;
            }
        }
        return EnemyTier::SubzoneBoss;
    }

    EnemyTier::Normal
}

// ── Zone Color Palette ──────────────────────────────────────────────

pub struct ZoneColorPalette {
    pub primary: Color,
    pub secondary: Color,
}

/// Returns the zone color palette (ANSI-16 colors only).
pub fn zone_palette(zone_id: u32) -> ZoneColorPalette {
    match zone_id {
        1 => ZoneColorPalette {
            primary: Color::Green,
            secondary: Color::Yellow,
        },
        2 => ZoneColorPalette {
            primary: Color::DarkGray,
            secondary: Color::Green,
        },
        3 => ZoneColorPalette {
            primary: Color::Gray,
            secondary: Color::White,
        },
        4 => ZoneColorPalette {
            primary: Color::Magenta,
            secondary: Color::LightRed,
        },
        5 => ZoneColorPalette {
            primary: Color::LightRed,
            secondary: Color::Yellow,
        },
        6 => ZoneColorPalette {
            primary: Color::Cyan,
            secondary: Color::White,
        },
        7 => ZoneColorPalette {
            primary: Color::LightMagenta,
            secondary: Color::Cyan,
        },
        8 => ZoneColorPalette {
            primary: Color::Blue,
            secondary: Color::Cyan,
        },
        9 => ZoneColorPalette {
            primary: Color::White,
            secondary: Color::Yellow,
        },
        10 => ZoneColorPalette {
            primary: Color::Yellow,
            secondary: Color::White,
        },
        11 => ZoneColorPalette {
            primary: Color::LightRed,
            secondary: Color::Magenta,
        },
        // Ch.1 The Red Fault
        12 => ZoneColorPalette {
            primary: Color::Red,
            secondary: Color::DarkGray,
        }, // Splintered Rim
        13 => ZoneColorPalette {
            primary: Color::LightRed,
            secondary: Color::Yellow,
        }, // Ember Ravine
        14 => ZoneColorPalette {
            primary: Color::Red,
            secondary: Color::LightRed,
        }, // Heart of the Fault
        // Ch.2 The Mirror Scar
        15 => ZoneColorPalette {
            primary: Color::LightCyan,
            secondary: Color::White,
        }, // Shard Fields
        16 => ZoneColorPalette {
            primary: Color::LightMagenta,
            secondary: Color::LightCyan,
        }, // Refraction Steps
        17 => ZoneColorPalette {
            primary: Color::LightYellow,
            secondary: Color::White,
        }, // Hall of Second Suns
        // Ch.3 The Black Mouth
        18 => ZoneColorPalette {
            primary: Color::DarkGray,
            secondary: Color::Gray,
        }, // Ashen Verge
        19 => ZoneColorPalette {
            primary: Color::Gray,
            secondary: Color::Red,
        }, // Throat of the World
        20 => ZoneColorPalette {
            primary: Color::Magenta,
            secondary: Color::DarkGray,
        }, // The Black Mouth
        // Ch.4 The Hollow Throne
        21 => ZoneColorPalette {
            primary: Color::Yellow,
            secondary: Color::Gray,
        }, // Sunken Processional
        22 => ZoneColorPalette {
            primary: Color::White,
            secondary: Color::LightBlue,
        }, // The Pale Archive
        23 => ZoneColorPalette {
            primary: Color::LightMagenta,
            secondary: Color::Yellow,
        }, // The Hollow Throne
        // Ch.5 The Wailing Reach
        24 => ZoneColorPalette {
            primary: Color::Blue,
            secondary: Color::DarkGray,
        }, // The Stillborn Sea
        25 => ZoneColorPalette {
            primary: Color::LightMagenta,
            secondary: Color::LightCyan,
        }, // Resonance Fault
        26 => ZoneColorPalette {
            primary: Color::LightBlue,
            secondary: Color::White,
        }, // The Wailing Reach
        // Ch.6 The Origin Wound
        27 => ZoneColorPalette {
            primary: Color::Green,
            secondary: Color::DarkGray,
        }, // The Scar Root
        28 => ZoneColorPalette {
            primary: Color::Magenta,
            secondary: Color::Blue,
        }, // Echoing Abyss
        29 => ZoneColorPalette {
            primary: Color::DarkGray,
            secondary: Color::White,
        }, // Threshold of Silence
        30 => ZoneColorPalette {
            primary: Color::LightRed,
            secondary: Color::White,
        }, // The Origin Wound
        // Loom Zones
        31 => ZoneColorPalette {
            primary: Color::LightYellow,
            secondary: Color::DarkGray,
        }, // Threadbare Wastes
        32 => ZoneColorPalette {
            primary: Color::LightCyan,
            secondary: Color::Gray,
        }, // Spindle Hollow
        33 => ZoneColorPalette {
            primary: Color::LightGreen,
            secondary: Color::Yellow,
        }, // The Weft Expanse
        34 => ZoneColorPalette {
            primary: Color::Yellow,
            secondary: Color::LightGreen,
        }, // Heart of the Thread Wilds
        35 => ZoneColorPalette {
            primary: Color::LightBlue,
            secondary: Color::LightYellow,
        }, // Loom's Edge
        36 => ZoneColorPalette {
            primary: Color::Cyan,
            secondary: Color::LightMagenta,
        }, // Shuttle Run
        37 => ZoneColorPalette {
            primary: Color::LightMagenta,
            secondary: Color::White,
        }, // The Pattern Gate
        38 => ZoneColorPalette {
            primary: Color::LightCyan,
            secondary: Color::Yellow,
        }, // Heart of the Woven Frontier
        39 => ZoneColorPalette {
            primary: Color::LightRed,
            secondary: Color::DarkGray,
        }, // Frayed Reaches
        40 => ZoneColorPalette {
            primary: Color::Gray,
            secondary: Color::LightRed,
        }, // The Loose Ends
        41 => ZoneColorPalette {
            primary: Color::Magenta,
            secondary: Color::LightCyan,
        }, // Tangle of Fates
        42 => ZoneColorPalette {
            primary: Color::Red,
            secondary: Color::LightMagenta,
        }, // Heart of the Unraveling
        43 => ZoneColorPalette {
            primary: Color::LightBlue,
            secondary: Color::White,
        }, // The Blueprint Halls
        44 => ZoneColorPalette {
            primary: Color::Yellow,
            secondary: Color::LightBlue,
        }, // Architect's Loom
        45 => ZoneColorPalette {
            primary: Color::Blue,
            secondary: Color::LightYellow,
        }, // Tapestry of Stars
        46 => ZoneColorPalette {
            primary: Color::White,
            secondary: Color::Yellow,
        }, // Heart of the Grand Design
        47 => ZoneColorPalette {
            primary: Color::LightCyan,
            secondary: Color::White,
        }, // The Last Shuttle
        48 => ZoneColorPalette {
            primary: Color::Magenta,
            secondary: Color::White,
        }, // Reality's Seam
        49 => ZoneColorPalette {
            primary: Color::LightGreen,
            secondary: Color::White,
        }, // The World Loom
        50 => ZoneColorPalette {
            primary: Color::LightYellow,
            secondary: Color::White,
        }, // The Origin Thread
        _ => ZoneColorPalette {
            primary: Color::Red,
            secondary: Color::Yellow,
        },
    }
}

// ── Sprite Color Palette (RGB-based for pixel art) ───────────────────

pub struct SpriteColorPalette {
    pub dark: Color,      // outline - very dark version of body
    pub body: Color,      // primary body color
    pub shade: Color,     // dimmed body (~60% of body)
    pub eye: Color,       // accent color (from zone secondary)
    pub highlight: Color, // bright accent (~130% of body, clamped to 255)
}

/// Converts an ANSI-16 color to an approximate RGB tuple.
pub fn ansi_to_rgb(color: Color) -> (u8, u8, u8) {
    match color {
        Color::Black => (0, 0, 0),
        Color::Red => (170, 0, 0),
        Color::Green => (0, 170, 0),
        Color::Yellow => (170, 170, 0),
        Color::Blue => (0, 0, 170),
        Color::Magenta => (170, 0, 170),
        Color::Cyan => (0, 170, 170),
        Color::Gray => (170, 170, 170),
        Color::DarkGray => (85, 85, 85),
        Color::LightRed => (255, 85, 85),
        Color::LightGreen => (85, 255, 85),
        Color::LightYellow => (255, 255, 85),
        Color::LightBlue => (85, 85, 255),
        Color::LightMagenta => (255, 85, 255),
        Color::LightCyan => (85, 255, 255),
        Color::White => (255, 255, 255),
        Color::Rgb(r, g, b) => (r, g, b),
        _ => (128, 128, 128),
    }
}

fn scale_channel(v: u8, factor: f32) -> u8 {
    ((v as f32 * factor).round() as u16).min(255) as u8
}

/// Relative luminance (WCAG 2.1) for an RGB triplet.
fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    fn linearize(c: u8) -> f32 {
        let s = c as f32 / 255.0;
        if s <= 0.03928 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * linearize(r) + 0.7152 * linearize(g) + 0.0722 * linearize(b)
}

/// Contrast ratio between two RGB colors (always >= 1.0).
fn contrast_ratio_rgb(a: (u8, u8, u8), b: (u8, u8, u8)) -> f32 {
    let la = relative_luminance(a.0, a.1, a.2) + 0.05;
    let lb = relative_luminance(b.0, b.1, b.2) + 0.05;
    if la > lb {
        la / lb
    } else {
        lb / la
    }
}

/// Builds a `SpriteColorPalette` from a zone id and enemy tier.
pub fn sprite_color_palette(zone_id: u32, tier: EnemyTier) -> SpriteColorPalette {
    let zone_pal = zone_palette(zone_id);

    // For zone boss tier, override primary to LightRed (bright)
    let primary_color = match tier {
        EnemyTier::ZoneBoss => Color::LightRed,
        EnemyTier::SubzoneBoss | EnemyTier::DungeonBoss => zone_pal.secondary,
        _ => zone_pal.primary,
    };

    let (pr, pg, pb) = ansi_to_rgb(primary_color);
    let (er, eg, eb) = ansi_to_rgb(zone_pal.secondary);

    // dark: ~20% of body per channel.
    let dark = Color::Rgb(
        scale_channel(pr, 0.20),
        scale_channel(pg, 0.20),
        scale_channel(pb, 0.20),
    );

    // body: the primary color
    let body = Color::Rgb(pr, pg, pb);

    // shade: ~60% of body
    let shade = Color::Rgb(
        scale_channel(pr, 0.60),
        scale_channel(pg, 0.60),
        scale_channel(pb, 0.60),
    );

    // eye: secondary zone color, blended toward White when contrast is low
    let eye_raw = (er, eg, eb);
    let eye = if contrast_ratio_rgb(eye_raw, (pr, pg, pb)) < 1.5 {
        Color::Rgb(
            ((er as u16 + 255) / 2) as u8,
            ((eg as u16 + 255) / 2) as u8,
            ((eb as u16 + 255) / 2) as u8,
        )
    } else {
        Color::Rgb(er, eg, eb)
    };

    // highlight: ~140% of body clamped to 255
    let hl_r = scale_channel(pr, 1.40);
    let hl_g = scale_channel(pg, 1.40);
    let hl_b = scale_channel(pb, 1.40);
    let highlight = if hl_r == pr && hl_g == pg && hl_b == pb {
        Color::Rgb(255, 255, 200)
    } else {
        Color::Rgb(hl_r, hl_g, hl_b)
    };

    SpriteColorPalette {
        dark,
        body,
        shade,
        eye,
        highlight,
    }
}

// ── Main Sprite Selection Function ──────────────────────────────────

/// Gets the archetype for an enemy: from its zone's suffix table, then from
/// boss keywords, then from the generic dungeon names, then the zone default.
pub fn get_archetype_for_enemy(enemy_name: &str, zone_id: u32) -> SpriteArchetype {
    // The suffix is the last word of the name
    let suffix = enemy_name.split_whitespace().last().unwrap_or(enemy_name);

    archetype_for_suffix(zone_id, suffix)
        .or_else(|| boss_name_archetype(enemy_name))
        .or_else(|| dungeon_generic_archetype(suffix))
        .unwrap_or_else(|| zone_default_archetype(zone_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_archetype_without_a_zone_table() {
        for (name, archetype) in [
            ("Grizzled Orc", SpriteArchetype::Humanoid),
            ("Dark Drake", SpriteArchetype::Avian),
            ("Unknown Monster", SpriteArchetype::Quadruped),
        ] {
            assert_eq!(get_archetype_for_enemy(name, 0), archetype, "{name}");
        }
    }

    #[test]
    fn test_zone_sprite_selection() {
        // Zone 1 (Meadow): Beetle -> INSECT
        assert_eq!(
            get_archetype_for_enemy("Meadow Beetle", 1),
            SpriteArchetype::Insect
        );

        // Zone 2 (Dark Forest): Spider -> INSECT
        assert_eq!(
            get_archetype_for_enemy("Shadow Spider", 2),
            SpriteArchetype::Insect
        );

        // Zone 5 (Volcanic): Phoenix -> AVIAN
        assert_eq!(
            get_archetype_for_enemy("Flame Phoenix", 5),
            SpriteArchetype::Avian
        );
    }

    #[test]
    fn test_zone_sprite_defaults() {
        // Unknown enemy name within a zone should get zone default
        // Zone 1 default: QUADRUPED
        assert_eq!(
            get_archetype_for_enemy("Unknown Creature", 1),
            SpriteArchetype::Quadruped
        );

        // Zone 8 default: SERPENT
        assert_eq!(
            get_archetype_for_enemy("Unknown Creature", 8),
            SpriteArchetype::Serpent
        );
    }

    #[test]
    fn test_zone_palette() {
        // Verify each zone returns a palette with ANSI-16 colors
        for zone_id in 1..=50 {
            let palette = zone_palette(zone_id);
            // Just verify primary and secondary are assigned
            assert!(
                palette.primary != palette.secondary,
                "Zone {} should have distinct primary/secondary colors",
                zone_id
            );
        }
    }

    #[test]
    fn test_unknown_enemies_get_the_zone_default() {
        for zone_id in 1..=50 {
            assert_eq!(
                get_archetype_for_enemy("SomeUnknown Enemy", zone_id),
                zone_default_archetype(zone_id),
                "Zone {zone_id}"
            );
        }
    }

    #[test]
    fn test_archetype_for_suffix_all_zones() {
        // Zone 1
        assert_eq!(
            archetype_for_suffix(1, "Beetle"),
            Some(SpriteArchetype::Insect)
        );
        assert_eq!(
            archetype_for_suffix(1, "Boar"),
            Some(SpriteArchetype::Quadruped)
        );
        assert_eq!(
            archetype_for_suffix(1, "Serpent"),
            Some(SpriteArchetype::Serpent)
        );
        assert_eq!(
            archetype_for_suffix(1, "Sprout"),
            Some(SpriteArchetype::Plant)
        );

        // Zone 4
        assert_eq!(
            archetype_for_suffix(4, "Skeleton"),
            Some(SpriteArchetype::Undead)
        );
        assert_eq!(
            archetype_for_suffix(4, "Mummy"),
            Some(SpriteArchetype::Undead)
        );
        assert_eq!(
            archetype_for_suffix(4, "Spirit"),
            Some(SpriteArchetype::Elemental)
        );
        assert_eq!(
            archetype_for_suffix(4, "Specter"),
            Some(SpriteArchetype::Horror)
        );

        // Zone 8
        assert_eq!(
            archetype_for_suffix(8, "Shark"),
            Some(SpriteArchetype::Aquatic)
        );
        assert_eq!(
            archetype_for_suffix(8, "Ray"),
            Some(SpriteArchetype::Aquatic)
        );
        assert_eq!(
            archetype_for_suffix(8, "Drowned"),
            Some(SpriteArchetype::Undead)
        );

        // Zone 9
        assert_eq!(
            archetype_for_suffix(9, "Griffin"),
            Some(SpriteArchetype::Avian)
        );
        assert_eq!(
            archetype_for_suffix(9, "Djinn"),
            Some(SpriteArchetype::Elemental)
        );

        // Zone 10
        assert_eq!(
            archetype_for_suffix(10, "Titan"),
            Some(SpriteArchetype::Titan)
        );
        assert_eq!(
            archetype_for_suffix(10, "Lord"),
            Some(SpriteArchetype::Humanoid)
        );
    }

    #[test]
    fn test_dungeon_generic_matching() {
        // Dungeon enemies with generic names should match via suffix
        assert_eq!(
            get_archetype_for_enemy("Grizzled Orc", 1),
            SpriteArchetype::Humanoid
        );

        assert_eq!(
            get_archetype_for_enemy("Elite Darken Horror", 3),
            SpriteArchetype::Horror
        );

        assert_eq!(
            get_archetype_for_enemy("Boss Savage Troll", 5),
            SpriteArchetype::Titan
        );
    }

    #[test]
    fn test_boss_name_matching() {
        // Named bosses should match via keyword
        assert_eq!(
            get_archetype_for_enemy("Sporeling Queen", 1),
            SpriteArchetype::Insect
        );

        assert_eq!(
            get_archetype_for_enemy("Frost Wyrm", 3),
            SpriteArchetype::Serpent
        );

        assert_eq!(
            get_archetype_for_enemy("Alpha Wolf", 2),
            SpriteArchetype::Quadruped
        );

        assert_eq!(
            get_archetype_for_enemy("Corrupted Treant", 2),
            SpriteArchetype::Titan
        );
    }

    #[test]
    fn test_enemy_tier_enum() {
        // Just test the enum values exist and are distinct
        assert_ne!(EnemyTier::Normal, EnemyTier::DungeonElite);
        assert_ne!(EnemyTier::SubzoneBoss, EnemyTier::ZoneBoss);
        assert_ne!(EnemyTier::DungeonBoss, EnemyTier::Normal);
    }

    #[test]
    fn test_pixel_sprites_are_valid() {
        let archetypes = [
            SpriteArchetype::Insect,
            SpriteArchetype::Quadruped,
            SpriteArchetype::Serpent,
            SpriteArchetype::Humanoid,
            SpriteArchetype::Avian,
            SpriteArchetype::Elemental,
            SpriteArchetype::Titan,
            SpriteArchetype::Horror,
            SpriteArchetype::Undead,
            SpriteArchetype::Aquatic,
            SpriteArchetype::Plant,
            SpriteArchetype::Fractured,
            SpriteArchetype::Molten,
            SpriteArchetype::Crystalline,
            SpriteArchetype::Mirrored,
            SpriteArchetype::Abyssal,
            SpriteArchetype::Devouring,
            SpriteArchetype::Regal,
            SpriteArchetype::Automaton,
            SpriteArchetype::Spectral,
            SpriteArchetype::Resonant,
            SpriteArchetype::Primordial,
            SpriteArchetype::Fossilized,
        ];

        for archetype in &archetypes {
            let ps = archetype.pixel_sprite();
            assert!(
                ps.rows.len() >= 2,
                "{:?} pixel sprite has fewer than 2 rows",
                archetype
            );
            // Each row must only contain valid pixel characters
            for (i, row) in ps.rows.iter().enumerate() {
                for ch in row.chars() {
                    assert!(
                        matches!(ch, '.' | 'D' | 'B' | 'S' | 'E' | 'H'),
                        "{:?} pixel sprite row {} contains invalid char '{}'",
                        archetype,
                        i,
                        ch
                    );
                }
            }
        }
    }

    #[test]
    fn test_sprite_color_palette_zones() {
        // Should return distinct colors for dark vs body
        for zone_id in 1..=11 {
            let pal = sprite_color_palette(zone_id, EnemyTier::Normal);
            assert_ne!(
                pal.dark, pal.body,
                "Zone {} dark and body should differ",
                zone_id
            );
        }
    }

    #[test]
    fn test_ansi_to_rgb_basic() {
        let (r, g, b) = ansi_to_rgb(Color::White);
        assert_eq!((r, g, b), (255, 255, 255));

        let (r, g, b) = ansi_to_rgb(Color::Black);
        assert_eq!((r, g, b), (0, 0, 0));
    }

    // ── Fracture Zone Sprite Tests ──────────────────────────────────────

    #[test]
    fn test_fracture_zone_palettes() {
        // All zones 12-30 should return non-fallback palettes
        for zone_id in 12..=30 {
            let palette = zone_palette(zone_id);
            // Verify not the generic Red/Yellow fallback
            assert!(
                !(matches!(palette.primary, Color::Red)
                    && matches!(palette.secondary, Color::Yellow)),
                "Zone {} should have a unique palette, not the generic fallback",
                zone_id
            );
        }
    }

    #[test]
    fn test_fracture_zone_palette_distinct_colors() {
        for zone_id in 12..=30 {
            let palette = zone_palette(zone_id);
            assert_ne!(
                palette.primary, palette.secondary,
                "Zone {} should have distinct primary/secondary colors",
                zone_id
            );
        }
    }

    #[test]
    fn test_fracture_zone_defaults() {
        // Each chapter should have its own default archetype
        for zone_id in 12..=14 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Fractured,
                "Zone {} should default to Fractured",
                zone_id
            );
        }
        for zone_id in 15..=17 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Crystalline,
                "Zone {} should default to Crystalline",
                zone_id
            );
        }
        for zone_id in 18..=20 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Abyssal,
                "Zone {} should default to Abyssal",
                zone_id
            );
        }
        for zone_id in 21..=23 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Regal,
                "Zone {} should default to Regal",
                zone_id
            );
        }
        for zone_id in 24..=26 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Spectral,
                "Zone {} should default to Spectral",
                zone_id
            );
        }
        for zone_id in 27..=30 {
            assert_eq!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Primordial,
                "Zone {} should default to Primordial",
                zone_id
            );
        }
    }

    #[test]
    fn test_fracture_suffix_known_all_zones() {
        // Every fracture zone should recognize all 5 of its suffixes
        let zone_suffixes: &[(u32, &[&str])] = &[
            (12, &["Stalker", "Hound", "Ram", "Brute", "Crawler"]),
            (13, &["Maw", "Knight", "Colossus", "Warden", "Fiend"]),
            (14, &["Breaker", "Cantor", "Regent", "Tyrant", "Revenant"]),
            (15, &["Hound", "Jackal", "Widow", "Watcher", "Echo"]),
            (
                16,
                &["Serpent", "Marshal", "Repeater", "Sentinel", "Engine"],
            ),
            (17, &["Wraith", "King", "Titan", "Chorus", "Herald"]),
            (18, &["Wing", "Revenant", "Forger", "Giant", "Shade"]),
            (19, &["Warden", "Behemoth", "Herd", "Devourer", "Judge"]),
            (20, &["Hunger", "Colossus", "Choir", "Crawler", "Remnant"]),
            (
                21,
                &["Sentinel", "Warden", "Knight", "Colossus", "Procession"],
            ),
            (22, &["Wraith", "Censor", "Construct", "Eater", "Archivist"]),
            (
                23,
                &["Warden", "Chancellor", "Guardian", "Absence", "Sovereign"],
            ),
            (
                24,
                &["Wanderer", "Phantom", "Leviathan", "Depthless", "Mother"],
            ),
            (25, &["Hound", "Dissonant", "Resonant", "Warden", "Chorus"]),
            (26, &["Stalker", "Undefined", "Bloom", "Flickerer", "Voice"]),
            (27, &["Creeper", "Horror", "Warden", "Rupture", "Root"]),
            (
                28,
                &["Echo", "Dweller", "Noise", "Once-Slain", "Reverberation"],
            ),
            (29, &["Walker", "Muted", "Beast", "Frequency", "Warden"]),
            (30, &["Guardian", "Titan", "Unbroken", "Heart", "Final"]),
        ];

        for (zone_id, suffixes) in zone_suffixes {
            for suffix in *suffixes {
                assert!(
                    archetype_for_suffix(*zone_id, suffix).is_some(),
                    "Zone {} should recognize suffix '{}'",
                    zone_id,
                    suffix
                );
            }
        }
    }

    #[test]
    fn test_fracture_archetype_for_suffix_sample() {
        // Spot-check key mappings
        assert_eq!(
            archetype_for_suffix(12, "Stalker"),
            Some(SpriteArchetype::Fractured)
        );
        assert_eq!(
            archetype_for_suffix(12, "Hound"),
            Some(SpriteArchetype::Molten)
        );
        assert_eq!(
            archetype_for_suffix(15, "Watcher"),
            Some(SpriteArchetype::Crystalline)
        );
        assert_eq!(
            archetype_for_suffix(17, "King"),
            Some(SpriteArchetype::Regal)
        );
        assert_eq!(
            archetype_for_suffix(19, "Devourer"),
            Some(SpriteArchetype::Devouring)
        );
        assert_eq!(
            archetype_for_suffix(20, "Hunger"),
            Some(SpriteArchetype::Devouring)
        );
        assert_eq!(
            archetype_for_suffix(21, "Sentinel"),
            Some(SpriteArchetype::Regal)
        );
        assert_eq!(
            archetype_for_suffix(22, "Censor"),
            Some(SpriteArchetype::Automaton)
        );
        assert_eq!(
            archetype_for_suffix(24, "Phantom"),
            Some(SpriteArchetype::Spectral)
        );
        assert_eq!(
            archetype_for_suffix(25, "Dissonant"),
            Some(SpriteArchetype::Resonant)
        );
        assert_eq!(
            archetype_for_suffix(27, "Root"),
            Some(SpriteArchetype::Primordial)
        );
        assert_eq!(
            archetype_for_suffix(28, "Once-Slain"),
            Some(SpriteArchetype::Fossilized)
        );
        assert_eq!(
            archetype_for_suffix(30, "Final"),
            Some(SpriteArchetype::Primordial)
        );
    }

    #[test]
    fn test_fracture_zones_never_fallback_to_quadruped() {
        // Zone defaults should NOT be the generic Quadruped fallback
        for zone_id in 12..=30 {
            assert_ne!(
                zone_default_archetype(zone_id),
                SpriteArchetype::Quadruped,
                "Zone {} should not use generic Quadruped default",
                zone_id
            );
        }
    }

    #[test]
    fn test_fracture_zone_sprite_color_palettes() {
        for zone_id in 12..=30 {
            let pal = sprite_color_palette(zone_id, EnemyTier::Normal);
            assert_ne!(
                pal.dark, pal.body,
                "Zone {} dark and body should differ",
                zone_id
            );
        }
    }

    #[test]
    fn test_fracture_visual_variety_per_zone() {
        // Each zone should have at least 2 distinct archetypes among its suffixes
        let zone_suffixes: &[(u32, &[&str])] = &[
            (12, &["Stalker", "Hound", "Ram", "Brute", "Crawler"]),
            (15, &["Hound", "Jackal", "Widow", "Watcher", "Echo"]),
            (20, &["Hunger", "Colossus", "Choir", "Crawler", "Remnant"]),
            (
                23,
                &["Warden", "Chancellor", "Guardian", "Absence", "Sovereign"],
            ),
            (27, &["Creeper", "Horror", "Warden", "Rupture", "Root"]),
            (30, &["Guardian", "Titan", "Unbroken", "Heart", "Final"]),
        ];

        for (zone_id, suffixes) in zone_suffixes {
            let mut archetypes: Vec<SpriteArchetype> = suffixes
                .iter()
                .filter_map(|s| archetype_for_suffix(*zone_id, s))
                .collect();
            archetypes.sort_by_key(|a| format!("{:?}", a));
            archetypes.dedup();
            assert!(
                archetypes.len() >= 2,
                "Zone {} should have at least 2 distinct archetypes, got {:?}",
                zone_id,
                archetypes
            );
        }
    }

    #[test]
    fn test_loom_zone_enemies_have_their_own_look() {
        for (name, zone_id, archetype) in [
            ("Frayed Bobbin", 31, SpriteArchetype::Automaton),
            ("Woven Weftwalker", 35, SpriteArchetype::Spectral),
            ("Loose Unmaker", 40, SpriteArchetype::Devouring),
            ("Grand Designer", 46, SpriteArchetype::Mirrored),
            ("First Loombinder", 50, SpriteArchetype::Abyssal),
        ] {
            assert_eq!(get_archetype_for_enemy(name, zone_id), archetype, "{name}");
        }
    }

    #[test]
    fn test_short_boss_keywords_match_whole_words_only() {
        assert_eq!(boss_name_archetype("Fray Hunter"), None);
        assert_eq!(boss_name_archetype("The Stone Procession"), None);
        assert_eq!(boss_name_archetype("Giant Ray").map(|_| ()), Some(()));
        assert_eq!(
            boss_name_archetype("Storm Roc"),
            Some(SpriteArchetype::Avian)
        );
    }
}
