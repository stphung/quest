//! Input-replay tests: drive `handle_game_input` headlessly through
//! [`InputHarness`](super::harness::InputHarness) and assert on the resulting
//! state, the returned [`InputResult`], and (for a couple) the rendered frame.
//!
//! These tests pin the parts of the priority chain that are easy to get wrong:
//! discovery-gated hotkeys, modal interception order, and Enter-only dismissal.

use super::harness::InputHarness;
use super::{GameOverlay, InputResult};
use crate::achievements::{AchievementCategory, AchievementId};
use crate::challenges::{create_challenge, ChallengeType};
use crate::core::clock::UtcTime;
use crate::core::offline::OfflineReport;
use crate::fixtures;
use crate::haven::HavenRoomId;
use crate::items::{EquipmentSlot, Rarity};
use crate::ui::achievement_browser_scene::AchievementBrowserState;
use crate::ui::title_browser_scene::TitleBrowserState;
use crate::utils::bug_report::{build_issue_url, test_support::FakeDesktop};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use ratatui::crossterm::event::KeyCode;

/// A harness on a fresh hero with the Haven discovered, so the `[H]` hotkey is
/// live. Nothing else is unlocked.
fn haven_ready() -> InputHarness {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.haven.discovered = true;
    h
}

#[test]
fn haven_hotkey_is_gated_on_discovery() {
    // Undiscovered: pressing [H] does nothing.
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    assert!(!h.haven.discovered);
    let result = h.char('h');
    assert!(!h.haven_ui.showing, "Haven opened without being discovered");
    assert_eq!(result, InputResult::Continue);

    // Discovered: pressing [H] opens the overlay; Esc closes it again.
    let mut h = haven_ready();
    h.char('h');
    assert!(h.haven_ui.showing, "[H] did not open the Haven overlay");
    h.press(KeyCode::Esc);
    assert!(!h.haven_ui.showing, "Esc did not close the Haven overlay");
}

#[test]
fn uppercase_hotkey_variant_also_opens_overlay() {
    let mut h = haven_ready();
    h.char('H');
    assert!(h.haven_ui.showing, "[Shift+H] should open the Haven too");
}

#[test]
fn soulforge_and_stormglass_hotkeys_are_gated_on_discovery() {
    // Soulforge: gated on `enhancement.discovered`.
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('s');
    assert!(!h.soulforge_ui.open, "Soulforge opened while undiscovered");
    h.enhancement.discovered = true;
    h.char('s');
    assert!(h.soulforge_ui.open, "[S] did not open the Soulforge");

    // Stormglass: gated on `state.stormglass_discovered`.
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('g');
    assert!(!h.exchange_ui.open, "Stormglass opened while undiscovered");
    h.state.stormglass_discovered = true;
    h.char('g');
    assert!(
        h.exchange_ui.open,
        "[G] did not open the Stormglass Exchange"
    );
}

#[test]
fn leviathan_modal_dismisses_only_on_enter() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::LeviathanEncounter {
        encounter_number: 1,
        lure_consumed: false,
    };

    // A non-Enter key is swallowed but leaves the modal up.
    let result = h.char('x');
    assert_eq!(result, InputResult::Continue);
    assert!(
        matches!(h.overlay, GameOverlay::LeviathanEncounter { .. }),
        "non-Enter key should not dismiss the Leviathan modal"
    );

    // Enter dismisses it.
    h.press(KeyCode::Enter);
    assert!(
        h.overlay_is_none(),
        "Enter should dismiss the Leviathan modal"
    );
}

#[test]
fn leviathan_catch_miss_modal_dismisses_only_on_enter() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::LeviathanCatchMiss {
        lure_consumed: false,
    };

    let result = h.char('x');
    assert_eq!(result, InputResult::Continue);
    assert!(
        matches!(h.overlay, GameOverlay::LeviathanCatchMiss { .. }),
        "non-Enter key should not dismiss the catch-miss modal"
    );

    h.press(KeyCode::Enter);
    assert!(
        h.overlay_is_none(),
        "Enter should dismiss the catch-miss modal"
    );
}

#[test]
fn active_modal_intercepts_background_hotkeys() {
    // Haven IS discovered, so [H] would normally open it...
    let mut h = haven_ready();
    // ...but a modal is up, and the priority chain must swallow the key first.
    h.overlay = GameOverlay::LeviathanEncounter {
        encounter_number: 1,
        lure_consumed: false,
    };

    h.char('h');
    assert!(
        !h.haven_ui.showing,
        "background [H] leaked through an active modal — priority chain broken"
    );
    assert!(matches!(h.overlay, GameOverlay::LeviathanEncounter { .. }));
}

#[test]
fn offline_welcome_dismisses_on_any_key() {
    // The offline-welcome modal (step 0) is dismissed by *any* key — unlike the
    // Enter-only Leviathan modals. Prove it across a few different keys.
    for code in [KeyCode::Char('q'), KeyCode::Esc, KeyCode::Char(' ')] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.overlay = GameOverlay::OfflineWelcome {
            report: OfflineReport::default(),
        };
        let result = h.press(code);
        assert!(
            h.overlay_is_none(),
            "OfflineWelcome should dismiss on {code:?}"
        );
        assert_eq!(result, InputResult::Continue);
    }
}

#[test]
fn replay_dsl_drives_a_sequence() {
    let mut h = haven_ready();
    // Open the Haven then back out, all in one compact script.
    h.replay("h");
    assert!(h.haven_ui.showing);
    h.replay("Esc");
    assert!(!h.haven_ui.showing);
}

#[test]
fn results_history_records_every_press() {
    let mut h = haven_ready();
    h.char('h');
    h.press(KeyCode::Esc);
    h.char('x'); // no-op on the base screen

    assert_eq!(h.results().len(), 3);
    assert_eq!(h.last(), Some(&InputResult::Continue));
    // Every base-screen navigation here is a no-op result.
    assert!(h.results().iter().all(|r| *r == InputResult::Continue));
}

#[test]
#[should_panic(expected = "not a known key name")]
fn replay_rejects_multichar_non_key_tokens() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    // "hello" is neither a single char nor a named key — this is a test-author
    // mistake, so the harness panics loudly rather than silently misfiring.
    h.replay("hello");
}

#[test]
fn render_shows_the_base_game_screen() {
    let h = InputHarness::new(fixtures::fresh("Hero", 0));
    let frame = h.render(120, 40);
    assert!(
        frame.contains("Hero"),
        "rendered frame should show the hero's name; got:\n{frame}"
    );
}

// -- InputResult → persistence contract -----------------------------------
//
// Every consequential key press returns a specific `InputResult` variant that
// the game loop turns into a save. Check both halves of the
// contract: they assert both the returned variant and the state mutation.

#[test]
fn prestige_confirm_prestiges_and_signals_a_save() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state.character_level = 999; // eligible for the next prestige tier
    h.overlay = GameOverlay::PrestigeConfirm;

    // The confirm key is 'y' (NOT Enter), and with no Vault built this takes the
    // direct-prestige path.
    let result = h.char('y');

    assert_eq!(
        result,
        InputResult::NeedsSave,
        "prestige must signal an immediate save"
    );
    assert_eq!(h.state.prestige_rank, 1, "prestige rank should increment");
    assert_eq!(h.state.character_level, 1, "prestige resets the character");
    assert!(h.overlay_is_none(), "the confirm dialog should close");
}

#[test]
fn prestige_confirm_cancel_keys_leave_state_untouched() {
    for cancel in [KeyCode::Esc, KeyCode::Char('n'), KeyCode::Char('N')] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.character_level = 999;
        h.overlay = GameOverlay::PrestigeConfirm;

        let result = h.press(cancel);

        assert_eq!(result, InputResult::Continue, "cancel is a no-op result");
        assert_eq!(
            h.state.prestige_rank, 0,
            "cancel must not prestige ({cancel:?})"
        );
        assert!(h.overlay_is_none(), "cancel closes the dialog ({cancel:?})");
    }
}

#[test]
fn prestige_confirm_ignores_non_action_keys() {
    // Enter reads as "confirm" in many dialogs, but this one acts only on
    // y / n / Esc — a stray Enter must not prestige and must leave the dialog up.
    for stray in [KeyCode::Enter, KeyCode::Char('x'), KeyCode::Char(' ')] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.character_level = 999;
        h.overlay = GameOverlay::PrestigeConfirm;

        let result = h.press(stray);

        assert_eq!(result, InputResult::Continue);
        assert_eq!(h.state.prestige_rank, 0, "{stray:?} must not prestige");
        assert!(
            matches!(h.overlay, GameOverlay::PrestigeConfirm),
            "{stray:?} should leave the confirm dialog open"
        );
    }
}

#[test]
fn vault_prestige_preserves_selected_item_and_signals_save() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state.character_level = 999;
    // A Vault at tier 3 preserves up to 5 items (VaultSlots values [1, 3, 5, 0]
    // by tier). `haven_built` puts the Vault at an invalid tier 4 → 0 slots, so
    // build it explicitly here.
    h.haven.discovered = true;
    h.haven.rooms.insert(HavenRoomId::Vault, 3);

    // Equip a full set so there is something to preserve — and something to wipe.
    let mut rng = ChaCha8Rng::seed_from_u64(1);
    fixtures::equip_all(&mut h.state, Rarity::Rare, Rarity::Rare, 50, &mut rng);
    assert!(h.state.equipment.get(EquipmentSlot::Weapon).is_some());

    h.overlay = GameOverlay::VaultSelection {
        selected_index: 0, // Weapon
        selected_slots: Vec::new(),
        confirm_pending: false,
    };

    // Select the weapon, then confirm. The confirm is one or two Enters
    // depending on Vault capacity (immediate at max, else a second Enter
    // confirms), so drive both and assert on the outcome + recorded save signal.
    h.press(KeyCode::Char(' ')); // toggle-select the weapon slot
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);

    assert_eq!(
        h.state.prestige_rank, 1,
        "vault prestige should increment rank"
    );
    assert!(
        h.overlay_is_none(),
        "the Vault overlay should close after prestige"
    );
    assert!(
        h.state.equipment.get(EquipmentSlot::Weapon).is_some(),
        "the Vault-selected weapon must survive prestige"
    );
    assert!(
        h.state.equipment.get(EquipmentSlot::Armor).is_none(),
        "unselected gear must be wiped by prestige"
    );
    assert!(
        h.results().contains(&InputResult::NeedsSave),
        "the vault prestige must signal a save; got {:?}",
        h.results()
    );
}

#[test]
fn selecting_a_title_signals_a_save() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.achievements.unlock(AchievementId::Level100, None); // grants a selectable title

    let mut title_browser = TitleBrowserState::new();
    title_browser.showing = true; // the title sub-browser has priority
    h.overlay = GameOverlay::Achievements {
        browser: AchievementBrowserState::new(),
        title_browser,
    };

    let result = h.press(KeyCode::Enter);

    assert_eq!(
        result,
        InputResult::NeedsSave,
        "choosing a title must signal a save"
    );
    assert_eq!(
        h.achievements.selected_title,
        Some(AchievementId::Level100),
        "the chosen title should be recorded on the account"
    );
}

#[test]
fn clearing_a_title_signals_a_save() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.achievements.unlock(AchievementId::Level100, None);
    h.achievements.selected_title = Some(AchievementId::Level100);

    let mut title_browser = TitleBrowserState::new();
    title_browser.showing = true;
    h.overlay = GameOverlay::Achievements {
        browser: AchievementBrowserState::new(),
        title_browser,
    };

    let result = h.press(KeyCode::Backspace);

    assert_eq!(
        result,
        InputResult::NeedsSave,
        "clearing a title must signal a save"
    );
    assert_eq!(
        h.achievements.selected_title, None,
        "the title should be cleared"
    );
}

// -- Achievement browser overlay -------------------------------------------

fn achievements_ready() -> InputHarness {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('a');
    h
}

#[test]
fn achievements_hotkey_opens_the_browser() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('a');
    assert!(
        matches!(h.overlay, GameOverlay::Achievements { .. }),
        "[A] should open the achievement browser"
    );
}

#[test]
fn achievement_browser_cycles_categories_and_closes_on_a_or_esc() {
    let mut h = achievements_ready();
    let GameOverlay::Achievements { ref browser, .. } = h.overlay else {
        panic!("expected the achievement browser overlay to be open");
    };
    assert_eq!(browser.selected_category, AchievementCategory::Combat);

    h.press(KeyCode::Right);
    let GameOverlay::Achievements { ref browser, .. } = h.overlay else {
        panic!("expected the achievement browser overlay to be open");
    };
    assert_eq!(
        browser.selected_category,
        AchievementCategory::Level,
        "[Right] should advance to the next category"
    );

    h.press(KeyCode::Left);
    let GameOverlay::Achievements { ref browser, .. } = h.overlay else {
        panic!("expected the achievement browser overlay to be open");
    };
    assert_eq!(
        browser.selected_category,
        AchievementCategory::Combat,
        "[Left] should go back to the previous category"
    );

    h.char('a'); // 'a' also closes the browser, matching the open hotkey
    assert!(h.overlay_is_none(), "[A] should close the browser again");

    let mut h = achievements_ready();
    h.press(KeyCode::Esc);
    assert!(h.overlay_is_none(), "Esc should also close the browser");
}

#[test]
fn achievement_browser_t_opens_the_nested_title_browser() {
    let mut h = achievements_ready();
    h.char('t');
    let GameOverlay::Achievements {
        ref title_browser, ..
    } = h.overlay
    else {
        panic!("expected the achievement browser overlay to be open");
    };
    assert!(
        title_browser.showing,
        "[T] should open the nested title browser"
    );
}

// -- Bug report / browser-link overlays ------------------------------------

#[test]
fn bug_report_hotkey_opens_overlay_with_a_summary() {
    let desktop = FakeDesktop::new();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('!');
    match &h.overlay {
        GameOverlay::BugReport {
            summary,
            clipboard_ready,
            error,
        } => {
            assert!(
                summary.contains("Hero"),
                "the bug report summary should mention the hero's name; got:\n{summary}"
            );
            assert!(clipboard_ready);
            assert_eq!(*error, None);
        }
        _ => panic!("['!'] should open the BugReport overlay"),
    }

    let copied = desktop.copied();
    assert_eq!(copied.len(), 1, "['!'] should copy the save data once");
    assert!(copied[0].contains("<summary>Character Save</summary>"));
    assert!(
        desktop.opened().is_empty(),
        "nothing should open until Enter is pressed"
    );
}

#[test]
fn bug_report_overlay_says_when_the_save_data_could_not_be_copied() {
    let _desktop = FakeDesktop::unavailable();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('!');
    assert!(matches!(
        h.overlay,
        GameOverlay::BugReport {
            clipboard_ready: false,
            error: Some(_),
            ..
        }
    ));
}

#[test]
fn bug_report_enter_opens_an_issue_with_the_summary_filled_in() {
    let desktop = FakeDesktop::new();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('!');
    let GameOverlay::BugReport { summary, .. } = &h.overlay else {
        panic!("['!'] should open the BugReport overlay");
    };
    let issue = build_issue_url(summary);

    h.press(KeyCode::Enter);
    assert_eq!(desktop.opened(), [issue]);
    assert!(h.overlay_is_none(), "the overlay closes once it has opened");
}

#[test]
fn bug_report_enter_shows_the_link_when_no_browser_opens() {
    let _desktop = FakeDesktop::unavailable();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('!');
    h.press(KeyCode::Enter);
    let GameOverlay::BrowserLink { url } = &h.overlay else {
        panic!("Enter should fall back to showing the link");
    };
    assert_eq!(url, "https://github.com/stphung/quest/issues/new");
}

#[test]
fn bug_report_overlay_closes_on_esc() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('!');
    assert!(matches!(h.overlay, GameOverlay::BugReport { .. }));
    h.press(KeyCode::Esc);
    assert!(
        h.overlay_is_none(),
        "Esc should close the bug report overlay"
    );
}

#[test]
fn browser_link_fallback_modal_closes_on_esc_only() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::BrowserLink {
        url: "https://example.com".to_string(),
    };
    h.char('x');
    assert!(
        !h.overlay_is_none(),
        "a stray key should not dismiss the browser-link modal"
    );

    let result = h.press(KeyCode::Esc);
    assert!(
        h.overlay_is_none(),
        "Esc should dismiss the browser-link modal"
    );
    assert_eq!(result, InputResult::Continue);
}

#[test]
fn t_does_nothing_during_play() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    let result = h.char('t');
    assert_eq!(result, InputResult::Continue);
    assert!(h.overlay_is_none());
}

// -- Discovery / celebration modal family -----------------------------------
//
// HavenDiscovery, SoulforgeDiscovery, StormglassDiscovery, DeepDiscovery,
// LoomDiscovery, VesselDiscovery, FractureRegionUnlock, and
// PatternMilestoneUnlock all share `handle_dismiss_overlay`: Enter or Esc
// dismisses, anything else is swallowed and leaves the modal up.

type OverlayFactory = (&'static str, fn() -> GameOverlay);

#[test]
fn discovery_and_celebration_modals_dismiss_on_enter_or_esc_only() {
    let overlays: Vec<OverlayFactory> = vec![
        ("HavenDiscovery", || GameOverlay::HavenDiscovery),
        ("SoulforgeDiscovery", || GameOverlay::SoulforgeDiscovery),
        ("StormglassDiscovery", || GameOverlay::StormglassDiscovery),
        ("DeepDiscovery", || GameOverlay::DeepDiscovery),
        ("LoomDiscovery", || GameOverlay::LoomDiscovery),
        ("VesselDiscovery", || GameOverlay::VesselDiscovery),
        ("FractureRegionUnlock", || {
            GameOverlay::FractureRegionUnlock {
                region: crate::zones::FractureRegion::RedFault,
            }
        }),
        ("PatternMilestoneUnlock", || {
            GameOverlay::PatternMilestoneUnlock {
                milestone: crate::loom::PatternMilestone::ThreadWilds,
            }
        }),
    ];

    for (name, make) in overlays {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.overlay = make();
        h.char('x');
        assert!(
            !h.overlay_is_none(),
            "{name}: a stray key should not dismiss the modal"
        );

        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.overlay = make();
        h.press(KeyCode::Enter);
        assert!(
            h.overlay_is_none(),
            "{name}: Enter should dismiss the modal"
        );

        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.overlay = make();
        h.press(KeyCode::Esc);
        assert!(h.overlay_is_none(), "{name}: Esc should dismiss the modal");
    }
}

#[test]
fn achievement_unlocked_modal_dismisses_on_enter_esc_or_space_only() {
    for code in [KeyCode::Enter, KeyCode::Esc, KeyCode::Char(' ')] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.overlay = GameOverlay::AchievementUnlocked {
            achievements: vec![AchievementId::Level100],
        };
        h.press(code);
        assert!(
            h.overlay_is_none(),
            "{code:?} should dismiss the achievement-unlocked modal"
        );
    }

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::AchievementUnlocked {
        achievements: vec![AchievementId::Level100],
    };
    h.char('x');
    assert!(
        !h.overlay_is_none(),
        "a stray key should not dismiss the achievement-unlocked modal"
    );
}

// -- Quit confirmation -------------------------------------------------------

#[test]
fn quit_confirm_enter_quits_other_keys_cancel() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::QuitConfirm;
    let result = h.press(KeyCode::Enter);
    assert_eq!(result, InputResult::QuitToSelect);

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.overlay = GameOverlay::QuitConfirm;
    let result = h.press(KeyCode::Esc);
    assert_eq!(result, InputResult::Continue);
    assert!(
        h.overlay_is_none(),
        "canceling quit should close the confirm dialog"
    );
}

#[test]
fn esc_quits_directly_when_no_challenges_are_pending() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    assert!(h.state.challenge_menu.challenges.is_empty());
    let result = h.press(KeyCode::Esc);
    assert_eq!(result, InputResult::QuitToSelect);
}

#[test]
fn esc_warns_before_quitting_when_challenges_are_pending() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Rune));
    let result = h.press(KeyCode::Esc);
    assert_eq!(
        result,
        InputResult::Continue,
        "Esc with pending challenges should not quit immediately"
    );
    assert!(matches!(h.overlay, GameOverlay::QuitConfirm));
}

// -- Deep / Loom / Ascension hotkeys ----------------------------------------

#[test]
fn deep_hotkey_is_gated_on_discovery() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('d');
    assert!(!h.deep_ui.open, "The Deep opened without being discovered");

    h.deep_state.persistent.discovered = true;
    h.char('d');
    assert!(h.deep_ui.open, "[D] did not open The Deep");
}

/// The text of The Deep's overlay, which `InputHarness::render` doesn't draw.
fn render_deep(h: &InputHarness, width: u16, height: u16) -> String {
    use ratatui::{backend::TestBackend, Terminal};

    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            let ctx = crate::ui::responsive::LayoutContext::from_frame(frame);
            crate::ui::deep_scene::render_deep_overlay(
                frame,
                area,
                &h.deep_state,
                &h.deep_ui,
                None,
                &ctx,
            );
        })
        .unwrap();
    terminal.backend().to_string()
}

#[test]
fn prestige_shows_no_farewell_for_mercenaries_that_stay() {
    // Without a Vault, and through the Vault screen.
    for vault_tier in [0, 3] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.character_level = 999;
        if vault_tier > 0 {
            h.haven.rooms.insert(HavenRoomId::Vault, vault_tier);
        }
        crate::deep::complete_discovery(&mut h.deep_state, &mut ChaCha8Rng::seed_from_u64(1));
        let mercs = h.deep_state.session.roster.len();
        assert!(mercs > 0);

        h.overlay = GameOverlay::PrestigeConfirm;
        h.char('y');
        if vault_tier > 0 {
            h.press(KeyCode::Enter);
            h.press(KeyCode::Enter);
        }
        assert_eq!(h.state.prestige_rank, 1);
        assert_eq!(h.deep_state.session.roster.len(), mercs);

        h.char('d');
        let screen = render_deep(&h, 160, 45);
        assert!(
            !screen.contains("Claims Another Generation"),
            "nobody left, so there is nobody to bid farewell:\n{screen}"
        );
        // The first key press reaches the screen instead of a window over it.
        let view = h.deep_ui.view;
        h.press(KeyCode::Right);
        assert_ne!(h.deep_ui.view, view);
    }
}

#[test]
fn deep_breakthrough_does_not_ask_for_a_medic() {
    use crate::deep::{DeepView, MercArchetype, MissionType};

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    crate::deep::complete_discovery(&mut h.deep_state, &mut ChaCha8Rng::seed_from_u64(1));
    h.deep_state
        .session
        .roster
        .retain(|_, m| m.archetype != MercArchetype::Medic);
    h.deep_state.session.active_missions.clear();
    for merc in h.deep_state.session.roster.values_mut() {
        merc.status = crate::deep::MercStatus::Available;
    }
    for layer in 1..8 {
        h.deep_state.persistent.layer_record_mut(layer).cleared = true;
    }
    h.deep_state.persistent.deepest_layer_reached = 8;
    h.deep_state.session.warband_marks = 5_000;
    h.deep_state.session.available_missions = crate::deep::missions::generate_mission_pool(
        &h.deep_state.persistent,
        &[],
        &mut ChaCha8Rng::seed_from_u64(1),
    );
    let breakthrough = h
        .deep_state
        .session
        .available_missions
        .iter()
        .position(|m| m.mission_type == MissionType::Breakthrough)
        .expect("Layer 8 offers a Breakthrough");
    h.deep_ui.open = true;
    h.deep_ui.view = DeepView::NewMission;
    h.deep_ui.selected_index = breakthrough;

    let assert_no_demand = |h: &InputHarness| {
        for (width, height) in [(160, 45), (100, 30), (80, 24), (60, 20)] {
            let screen = render_deep(h, width, height);
            assert!(screen.contains("Brea"), "wrong screen:\n{screen}");
            for demand in ["Medic missing", "Medic req", "(required", "(not in roster"] {
                assert!(!screen.contains(demand), "shows {demand:?}:\n{screen}");
            }
        }
    };
    assert_no_demand(&h);
    h.press(KeyCode::Enter);
    h.char(' ');
    assert_eq!(h.deep_ui.staged_squad.len(), 1);
    assert_no_demand(&h);

    assert_eq!(h.press(KeyCode::Enter), InputResult::NeedsSave);
    assert_eq!(h.deep_state.session.active_missions.len(), 1);
}

#[test]
fn deep_mission_screen_does_not_announce_check_in_events() {
    use crate::deep::DeepView;

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    // A running Expedition, launched the way the game does: without events.
    h.deep_state = fixtures::deep_state_active(UtcTime::now());
    h.deep_ui.open = true;
    h.deep_ui.view = DeepView::Active;

    let screen = render_deep(&h, 160, 45);
    assert!(screen.contains("Expedition"), "wrong screen:\n{screen}");
    assert!(
        !screen.contains("Evt"),
        "counts down to an event:\n{screen}"
    );

    h.press(KeyCode::Enter);
    let message = h.deep_ui.flash_message.clone().expect("Enter answers");
    assert!(!message.contains("event"), "{message}");
}

#[test]
fn loom_hotkey_is_gated_on_discovery() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('l');
    assert!(!h.loom_ui.open, "Loom opened without being discovered");

    h.loom_state.persistent.discovered = true;
    h.char('l');
    assert!(h.loom_ui.open, "[L] did not open the Loom of Worlds");
}

#[test]
fn loom_blocked_build_explains_how_to_get_each_missing_input() {
    use ratatui::{backend::TestBackend, Terminal};

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    crate::loom::complete_discovery(&mut h.loom_state);
    h.loom_state.persistent.patterns[0].completed = true;
    // Forged Light needs Ember (already unlocked) and Void Essence.
    assert!(matches!(h.replay("l b Down Enter"), InputResult::Continue));
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal
        .draw(|frame| {
            crate::ui::loom_scene::render_loom_overlay(
                frame,
                frame.area(),
                &mut h.loom_state,
                &mut h.loom_ui,
                0,
            );
        })
        .unwrap();
    let screen = terminal.backend().to_string();
    assert!(screen.contains("Unlock the Void Condenser for Void Essence."));
    assert!(screen.contains("at least half full for 2h, or both for 1h."));
    assert!(!screen.contains("lower-tier shuttle"));

    for pattern in h.loom_state.persistent.patterns.iter_mut().take(8) {
        pattern.completed = true;
    }
    // Condensed Ember needs a shuttle for Stillborn Song.
    h.replay("Esc b Right Enter");
    let crate::loom::BuildStep::Blocked { message } = h.loom_ui.build.unwrap().step else {
        panic!("expected a missing shuttle");
    };
    assert!(message.contains("lower-tier shuttle for Stillborn Song"));
    assert!(!message.contains("extractor"));
}

/// A harness eligible for Ascension I: the Deep is discovered, layer 3 is
/// reached (Ascension I's gate), and enough PR is banked to afford it.
fn ascension_ready() -> InputHarness {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.deep_state.persistent.discovered = true;
    h.deep_state.persistent.deepest_layer_reached = 3;
    h.state.prestige_rank = 35;
    h
}

#[test]
fn ascension_hotkey_is_gated_on_deep_discovery_and_layer_gate() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('u');
    assert!(!matches!(h.overlay, GameOverlay::AscensionConfirm));

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.deep_state.persistent.discovered = true; // layer 0 < 3: gate not met
    h.char('u');
    assert!(
        !matches!(h.overlay, GameOverlay::AscensionConfirm),
        "Ascension should stay gated until the Deep-layer requirement is met"
    );

    let mut h = ascension_ready();
    h.char('u');
    assert!(matches!(h.overlay, GameOverlay::AscensionConfirm));
}

#[test]
fn ascension_confirm_ascends_and_signals_a_save() {
    let mut h = ascension_ready();
    h.overlay = GameOverlay::AscensionConfirm;

    let result = h.char('y');

    assert_eq!(
        h.state.ascension_level, 1,
        "ascension level should increment"
    );
    assert_eq!(
        h.state.prestige_rank, 0,
        "Ascension I's 35 PR cost should be deducted"
    );
    assert!(h.overlay_is_none());
    assert!(
        matches!(result, InputResult::NeedsSave),
        "ascending must signal a save; got {result:?}"
    );
}

#[test]
fn ascension_confirm_cancel_keys_leave_state_untouched() {
    for cancel in [KeyCode::Esc, KeyCode::Char('n'), KeyCode::Char('N')] {
        let mut h = ascension_ready();
        h.overlay = GameOverlay::AscensionConfirm;

        let result = h.press(cancel);

        assert_eq!(result, InputResult::Continue);
        assert_eq!(h.state.ascension_level, 0, "{cancel:?} must not ascend");
        assert!(h.overlay_is_none(), "{cancel:?} should close the dialog");
    }
}

// -- Debug menu ---------------------------------------------------------

#[test]
fn debug_menu_backtick_toggles_and_navigates_categories() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.debug_mode = true;

    h.char('`');
    assert!(h.debug_menu.is_open, "backtick should open the debug menu");

    h.press(KeyCode::Tab);
    assert_eq!(
        h.debug_menu.selected_category, 1,
        "Tab should advance to the next category"
    );

    h.char('`');
    assert!(
        !h.debug_menu.is_open,
        "backtick should close the debug menu again"
    );
}

#[test]
fn debug_menu_is_inert_without_debug_mode() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    assert!(!h.debug_mode);
    h.char('`');
    assert!(
        !h.debug_menu.is_open,
        "backtick should do nothing outside debug mode"
    );
}

#[test]
fn debug_menu_haven_discovery_action_opens_the_discovery_modal() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.debug_mode = true;
    h.debug_menu.open();
    h.debug_menu.selected_category = 1; // World
    h.debug_menu.selected_index = 2; // Trigger Haven Discovery

    h.press(KeyCode::Enter);

    assert!(
        matches!(h.overlay, GameOverlay::HavenDiscovery),
        "triggering the Haven Discovery debug action should open the discovery modal"
    );
    assert!(
        h.haven.discovered,
        "the debug action should also flip the discovery flag"
    );
}

// -- Challenge menu -----------------------------------------------------

#[test]
fn tab_opens_the_challenge_menu_once_a_challenge_is_pending() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.press(KeyCode::Tab);
    assert!(
        !h.state.challenge_menu.is_open,
        "Tab should do nothing with no challenges pending"
    );

    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Rune));
    h.press(KeyCode::Tab);
    assert!(
        h.state.challenge_menu.is_open,
        "[Tab] should open the challenge menu once a challenge is pending"
    );
}

#[test]
fn challenge_menu_navigates_opens_detail_and_declines() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Rune));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Snake));
    h.state.challenge_menu.open();

    assert_eq!(h.state.challenge_menu.selected_index, 0);
    h.press(KeyCode::Down);
    assert_eq!(h.state.challenge_menu.selected_index, 1);
    h.press(KeyCode::Up);
    assert_eq!(h.state.challenge_menu.selected_index, 0);

    h.press(KeyCode::Enter); // opens the difficulty-select detail view
    assert!(h.state.challenge_menu.viewing_detail);

    h.char('d'); // decline from the detail view
    assert_eq!(
        h.state.challenge_menu.challenges.len(),
        1,
        "declining should remove the selected challenge"
    );
    assert!(
        h.state.challenge_menu.is_open,
        "one challenge remains, so the menu should stay open"
    );

    h.press(KeyCode::Esc);
    assert!(!h.state.challenge_menu.is_open);
}

#[test]
fn sigil_matrix_menu_shows_no_penalty_for_mistakes() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Sudoku));
    h.replay("Tab Enter");

    // At 80×30 the challenge description has room for only one line.
    let frame = h.render(80, 30);
    assert!(frame.contains("Correct mistakes without penalty"));
}

#[test]
fn challenge_menu_accepting_a_challenge_starts_the_minigame() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Rune));
    h.state.challenge_menu.open();

    h.press(KeyCode::Enter); // open detail
    h.press(KeyCode::Enter); // accept at the default difficulty

    assert!(
        h.state.active_minigame.is_some(),
        "accepting a challenge should start its minigame"
    );
    assert!(
        !h.state.challenge_menu.is_open,
        "the menu should close once a challenge is accepted"
    );
}

#[test]
fn active_minigame_intercepts_background_hotkeys() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state
        .challenge_menu
        .add_challenge(create_challenge(&ChallengeType::Rune));
    h.state.challenge_menu.open();
    h.press(KeyCode::Enter); // open detail
    h.press(KeyCode::Enter); // accept -> starts the Rune minigame
    assert!(h.state.active_minigame.is_some());

    // Haven IS discovered, so [H] would normally open it, but an active
    // minigame (step 6) must swallow the key before base hotkeys (step 9) see it.
    h.haven.discovered = true;
    h.char('h');
    assert!(
        !h.haven_ui.showing,
        "an active minigame must swallow background hotkeys"
    );
}

// -- Remaining base-game hotkeys ---------------------------------------

#[test]
fn wiki_hotkey_opens_the_wiki() {
    let desktop = FakeDesktop::new();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('w');
    assert_eq!(
        desktop.opened(),
        ["https://github.com/stphung/quest/wiki"],
        "[W] should open the wiki once"
    );
    assert!(h.overlay_is_none());
}

#[test]
fn wiki_hotkey_shows_the_link_when_no_browser_opens() {
    let _desktop = FakeDesktop::unavailable();
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('w');
    let GameOverlay::BrowserLink { url } = &h.overlay else {
        panic!("[W] should fall back to showing the link");
    };
    assert_eq!(url, "https://github.com/stphung/quest/wiki");
}

#[test]
fn achievement_browser_cycling_wraps_around_every_category() {
    fn browser(h: &InputHarness) -> &AchievementBrowserState {
        match &h.overlay {
            GameOverlay::Achievements { browser, .. } => browser,
            _ => panic!("achievement browser not open"),
        }
    }

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('a');
    assert_eq!(browser(&h).selected_category, AchievementCategory::Combat);

    h.press(KeyCode::Left);
    assert_eq!(browser(&h).selected_category, AchievementCategory::Stats);
    h.press(KeyCode::Right);
    assert_eq!(browser(&h).selected_category, AchievementCategory::Combat);

    // Tab once switched acts. There is one list now, and Tab does nothing.
    h.press(KeyCode::Down);
    let before = (browser(&h).selected_category, browser(&h).selected_index);
    assert_eq!(h.press(KeyCode::Tab), InputResult::Continue);
    assert_eq!(
        (browser(&h).selected_category, browser(&h).selected_index),
        before
    );
}

// -- The Vessel screen and the departure ----------------------------------

/// Signal, Ascension X, the ranks (and `spare` more), and all 28 Woven
/// Patterns.
#[cfg(test)]
fn make_the_vessel_ready(h: &mut InputHarness, spare: u64) {
    h.state.vessel_signal_discovered = true;
    h.state.ascension_level = crate::vessel::LAUNCH_REQUIRED_ASCENSION;
    h.state.prestige_rank = crate::vessel::LAUNCH_PR_COST + spare;
    crate::loom::initialize_loom(&mut h.loom_state);
    crate::loom::complete_discovery(&mut h.loom_state);
    let patterns = &mut h.loom_state.persistent.patterns;
    for p in patterns
        .iter_mut()
        .take(crate::vessel::LAUNCH_REQUIRED_PATTERNS)
    {
        p.completed = true;
    }
}

/// The text of the Vessel screen or the departure, whichever is open.
/// `InputHarness::render` doesn't draw them.
#[cfg(test)]
fn render_vessel(h: &InputHarness) -> String {
    use ratatui::{backend::TestBackend, Terminal};

    let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
    terminal
        .draw(|frame| {
            let area = frame.area();
            let ctx = crate::ui::responsive::LayoutContext::from_frame(frame);
            match &h.overlay {
                GameOverlay::Vessel => crate::ui::vessel_scene::render_vessel_overlay(
                    frame,
                    area,
                    &h.state,
                    &h.loom_state,
                    &ctx,
                ),
                GameOverlay::VesselDeparture(departure) => {
                    crate::ui::vessel_scene::render_departure(frame, area, departure)
                }
                _ => panic!("neither the Vessel screen nor the departure is open"),
            }
        })
        .unwrap();
    terminal.backend().to_string()
}

/// The beat of the departure on screen, if it is playing.
#[cfg(test)]
fn departure_beat(h: &InputHarness) -> Option<u8> {
    match &h.overlay {
        GameOverlay::VesselDeparture(departure) => Some(departure.beat),
        _ => None,
    }
}

/// The hero panel names the key once there is a Vessel to look at.
#[test]
fn the_hero_panel_points_to_the_vessel_once_the_signal_is_found() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    for (width, height) in [(160, 45), (120, 40), (80, 30)] {
        h.state.vessel_signal_discovered = false;
        h.state.vessel_departure_seen = false;
        assert!(!h.render(width, height).contains("[V] Vessel"));

        h.state.vessel_signal_discovered = true;
        let waiting = h.render(width, height);
        assert!(
            waiting.contains("The branch withers... [V] Vessel"),
            "{waiting}"
        );

        h.state.vessel_departure_seen = true;
        let seen = h.render(width, height);
        assert!(seen.contains("The Vessel awaits [V] Vessel"), "{seen}");
    }
}

#[test]
fn the_vessel_screen_opens_once_the_signal_is_found() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.char('v');
    assert!(h.overlay_is_none(), "no signal, no Vessel");

    h.state.vessel_signal_discovered = true;
    for v in ['v', 'V'] {
        h.char(v);
        assert!(matches!(h.overlay, GameOverlay::Vessel), "[{v}]");
        assert!(render_vessel(&h).contains("The Origin Thread has spoken"));
        h.press(KeyCode::Esc);
        assert!(h.overlay_is_none());
    }
}

#[test]
fn enter_does_nothing_before_the_vessel_is_ready() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    make_the_vessel_ready(&mut h, 0);
    h.state.prestige_rank -= 1;
    h.char('v');
    assert!(!render_vessel(&h).contains("[Enter]"));
    assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    assert!(matches!(h.overlay, GameOverlay::Vessel));
    assert!(!h.state.vessel_departure_seen);
}

/// The whole of Act I's ending: five scenes, nothing spent, saved once, and
/// the hero still at home afterwards.
#[test]
fn watching_the_departure_spends_nothing_and_is_saved_once() {
    use crate::vessel::departure::BEAT_COUNT;
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    make_the_vessel_ready(&mut h, 5);
    let ranks = h.state.prestige_rank;
    let patterns = h.loom_state.persistent.completed_pattern_count();

    h.char('v');
    let screen = render_vessel(&h);
    assert!(screen.contains("[Enter] Watch the departure"), "{screen}");
    assert!(screen.contains("Nothing is spent"), "{screen}");
    assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    for beat in 1..BEAT_COUNT {
        assert_eq!(departure_beat(&h), Some(beat));
        let heading = crate::vessel::departure::beat(beat).heading;
        assert!(render_vessel(&h).contains(heading), "{heading}");
        assert!(!h.state.vessel_departure_seen, "not over at beat {beat}");
        assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    }
    assert_eq!(departure_beat(&h), Some(BEAT_COUNT));

    // Past the last scene: back on the Vessel screen, and saved at once.
    assert_eq!(h.press(KeyCode::Enter), InputResult::NeedsSave);
    assert!(matches!(h.overlay, GameOverlay::Vessel));
    assert!(h.state.vessel_departure_seen);
    assert_eq!(h.state.prestige_rank, ranks);
    assert_eq!(h.state.ascension_level, 10);
    assert_eq!(h.loom_state.persistent.completed_pattern_count(), patterns);
    assert!(render_vessel(&h).contains("[Enter] Watch the departure again"));

    // Watching it again changes nothing, so nothing is saved.
    for _ in 0..=BEAT_COUNT {
        assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    }
    assert!(matches!(h.overlay, GameOverlay::Vessel));

    // The hero plays on: the screen closes onto the game.
    h.press(KeyCode::Esc);
    assert!(h.overlay_is_none());
    assert!(h.render(120, 40).contains("Hero"));
}

#[test]
fn leaving_the_departure_early_does_not_count_as_watched() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    make_the_vessel_ready(&mut h, 0);
    h.char('v');
    h.press(KeyCode::Enter);
    h.press(KeyCode::Enter);
    assert_eq!(departure_beat(&h), Some(2));

    assert_eq!(h.press(KeyCode::Esc), InputResult::Continue);
    assert!(matches!(h.overlay, GameOverlay::Vessel));
    assert!(!h.state.vessel_departure_seen);

    // It starts over at the first scene.
    h.press(KeyCode::Enter);
    assert_eq!(departure_beat(&h), Some(1));
}

/// Nothing else happens while the departure plays: no key reaches the game.
#[test]
fn the_departure_takes_every_key() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    make_the_vessel_ready(&mut h, 0);
    h.haven.discovered = true;
    h.char('v');
    h.press(KeyCode::Enter);
    for key in ['h', 'p', 'a', 'v', 'q', ' '] {
        assert_eq!(h.char(key), InputResult::Continue, "[{key}]");
        assert_eq!(departure_beat(&h), Some(1), "[{key}]");
    }
    assert!(!h.haven_ui.showing);
}

/// Once watched, the departure stays open to a hero who has spent the ranks
/// since, and a second watch asks for no save.
#[test]
fn a_watched_departure_can_be_watched_again_after_spending_the_ranks() {
    use crate::vessel::departure::BEAT_COUNT;
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    h.state.vessel_signal_discovered = true;
    h.state.vessel_departure_seen = true;
    h.state.prestige_rank = 12;

    h.char('v');
    assert!(render_vessel(&h).contains("[Enter] Watch the departure again"));
    h.press(KeyCode::Enter);
    assert_eq!(departure_beat(&h), Some(1));
    for _ in 1..BEAT_COUNT {
        assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    }
    assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    assert!(matches!(h.overlay, GameOverlay::Vessel));
    assert_eq!(h.state.prestige_rank, 12);
}

#[test]
fn v_in_the_signal_window_opens_the_vessel_screen() {
    for v in ['v', 'V'] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.vessel_signal_discovered = true;
        // The kill that finds the signal also unlocks achievements.
        let mut waiting = std::collections::VecDeque::from([
            GameOverlay::VesselDiscovery,
            GameOverlay::AchievementUnlocked {
                achievements: vec![AchievementId::StormsEnd],
            },
        ]);
        let next = |h: &mut InputHarness, waiting: &mut _| {
            crate::main_helpers::messages::open_next_message(
                &mut h.overlay,
                waiting,
                false,
                &h.state,
            );
        };

        next(&mut h, &mut waiting);
        assert!(matches!(h.overlay, GameOverlay::VesselDiscovery));
        h.char(v);
        next(&mut h, &mut waiting);
        assert!(
            matches!(h.overlay, GameOverlay::Vessel),
            "[{v}] opens the Vessel screen, and the next message waits for it"
        );
        h.press(KeyCode::Esc);
        next(&mut h, &mut waiting);
        assert!(
            matches!(h.overlay, GameOverlay::AchievementUnlocked { .. }),
            "the waiting message follows once the Vessel screen is closed"
        );
    }
}

#[test]
fn a_sixth_mercenary_gets_an_explanation() {
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    crate::deep::complete_discovery(&mut h.deep_state, &mut ChaCha8Rng::seed_from_u64(1));
    let roster = &mut h.deep_state.session.roster;
    let mut merc = roster.values().next().unwrap().clone();
    for id in 101..104 {
        merc.id = id;
        roster.insert(id, merc.clone());
    }
    h.deep_ui.open = true;
    h.deep_ui.view = crate::deep::DeepView::NewMission;
    h.press(KeyCode::Enter);
    for _ in 0..5 {
        h.char(' ');
        h.press(KeyCode::Down);
    }
    h.char(' ');
    assert_eq!(h.deep_ui.staged_squad.len(), 5);
    assert_eq!(h.deep_ui.flash_message.as_deref(), Some("Squad full (5/5)"));
    assert!(render_deep(&h, 100, 30).contains("Squad full (5/5)"));
}

#[test]
fn deep_requires_a_fresh_selection_when_a_different_mission_reuses_the_slot() {
    use crate::deep::{DeepView, MissionType};

    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    crate::deep::complete_discovery(&mut h.deep_state, &mut ChaCha8Rng::seed_from_u64(1));
    h.deep_ui.open = true;
    h.deep_ui.view = DeepView::NewMission;
    h.deep_state.session.warband_marks = 500;
    h.replay("Enter Space");
    let squad = h.deep_ui.staged_squad.clone();
    assert_eq!(squad.len(), 1);

    // Isolate a change of mission type. The price and index still match.
    let offer = &mut h.deep_state.session.available_missions[0];
    let price = offer.marks_cost;
    let replacement = match offer.mission_type {
        MissionType::SupplyRun => MissionType::Recon,
        _ => MissionType::SupplyRun,
    };
    offer.mission_type = replacement;
    assert_eq!(h.replay("Enter"), InputResult::Continue);
    assert!(h.deep_state.session.active_missions.is_empty());
    assert_eq!(h.deep_state.session.warband_marks, 500);
    assert!(h.deep_state.session.roster[&squad[0]].is_available());
    assert!(h.deep_ui.staging_mission_index.is_none());
    assert!(h.deep_ui.staged_offer.is_none());
    assert!(h.deep_ui.staged_squad.is_empty());

    assert_eq!(h.replay("Enter Space Enter"), InputResult::NeedsSave);
    let active = &h.deep_state.session.active_missions;
    assert_eq!(active.len(), 1);
    assert_eq!(active[0].mission_type, replacement);
    assert_eq!(active[0].squad, squad);
    assert_eq!(h.deep_state.session.warband_marks, 500 - price);
    assert_eq!(h.deep_ui.view, DeepView::Active);
}

#[test]
fn deep_rejects_replaced_offers_and_help_cancels_a_promotion() {
    use crate::deep::DeepView;
    let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
    crate::deep::complete_discovery(&mut h.deep_state, &mut ChaCha8Rng::seed_from_u64(1));
    h.deep_state.session.warband_marks = 5_000;
    h.deep_ui.open = true;
    h.deep_ui.view = DeepView::NewMission;
    h.press(KeyCode::Enter);
    h.char(' ');
    assert_eq!(h.deep_ui.staged_squad.len(), 1);
    h.deep_state.session.available_missions[0].marks_cost += 1;
    assert_eq!(h.press(KeyCode::Enter), InputResult::Continue);
    assert_eq!(h.deep_state.session.warband_marks, 5000);
    assert!(h.deep_ui.staged_squad.is_empty());
    assert!(h
        .deep_ui
        .flash_message
        .as_deref()
        .unwrap()
        .contains("changed"));
    h.deep_ui.view = DeepView::Roster;
    h.deep_ui.promotion_pending = true;
    h.char('?');
    assert!(!h.deep_ui.promotion_pending);
}

#[test]
fn a_passive_rank_can_make_prestige_ineligible_while_confirming() {
    for vault in [false, true] {
        let mut h = InputHarness::new(fixtures::fresh("Hero", 0));
        h.state.character_level =
            crate::character::prestige::get_next_prestige_tier(0).required_level as u32;
        if vault {
            h.haven.rooms.insert(HavenRoomId::Vault, 1);
        }
        h.replay("p");
        if vault {
            h.replay("y Enter");
        }
        h.state.prestige_rank = 1;
        assert_eq!(
            h.replay(if vault { "Enter" } else { "y" }),
            InputResult::Continue
        );
        assert!(h.overlay_is_none());
        assert_eq!(h.state.prestige_rank, 1);
        assert!(h.state.character_level > 1);
    }
}
#[test]
fn message_shortcuts_and_achievement_section_keys_work_in_play() {
    let mut h = achievements_ready();
    h.haven.discovered = true;
    h.overlay = GameOverlay::HavenDiscovery;
    h.char('H');
    assert!(h.haven_ui.showing);
    h.replay("Esc");
    h.overlay = GameOverlay::AchievementUnlocked {
        achievements: vec![AchievementId::Level100],
    };
    h.char('a');
    let category = |h: &InputHarness| match &h.overlay {
        GameOverlay::Achievements { browser, .. } => browser.selected_category,
        _ => panic!("not browsing"),
    };
    let first = category(&h);
    h.char('>');
    assert_ne!(category(&h), first);
    h.char('<');
    assert_eq!(category(&h), first);
}

#[test]
fn the_advertised_shortcut_opens_each_discovered_screen() {
    let mut h = ascension_ready();
    h.overlay = GameOverlay::FractureRegionUnlock {
        region: crate::zones::FractureRegion::RedFault,
    };
    h.char('u');
    assert!(matches!(h.overlay, GameOverlay::AscensionConfirm));
    let mut h = ascension_ready();
    h.overlay = GameOverlay::DeepDiscovery;
    h.char('d');
    assert!(h.deep_ui.open);
    let mut h = ascension_ready();
    h.loom_state.persistent.discovered = true;
    h.overlay = GameOverlay::LoomDiscovery;
    h.char('l');
    assert!(h.loom_ui.open);
    let mut h = ascension_ready();
    h.enhancement.discovered = true;
    h.overlay = GameOverlay::SoulforgeDiscovery;
    h.char('s');
    assert!(h.soulforge_ui.open);
    let mut h = ascension_ready();
    h.state.stormglass_discovered = true;
    h.overlay = GameOverlay::StormglassDiscovery;
    h.char('g');
    assert!(h.exchange_ui.open);
}
