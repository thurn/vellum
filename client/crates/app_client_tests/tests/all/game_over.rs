//! The game over screen: the web interface's `GameOver` (`ui/src/screens/GameOver.tsx`) drawn
//! flat over a finished game.

use app_client::driver::{Duration, Page, Recording};
use game_hud::screens::game_over::{Command, GameOver, Message, Pile};
use glam::Vec2;
use kit_base::data::effect::Vfx;
use kit_scene::{Effect, FeatureSlot};
use kit_ui::input::{
    Button, Input as Device, KeyCode, Modifiers, Pointer, PointerKind, PointerPhase, Size, Tier,
};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_protocol::GameUpdate;
use vellum_protocol::ipc::{FixtureMessage, SubmitSideboardRequest};
use vellum_protocol::match_play::{
    DeckSplit, MatchId, MatchPhase, MatchReadiness, MatchView, MatchWins, SideboardConstraints,
};
use vellum_protocol::protocol::{Culprit, LossReason, OutcomeView, Side, Stall, Status, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const WINDOW: Size = Size {
    width: 1600.0,
    height: 900.0,
};

/// A page showing a game that ended with `outcome`, whose table holds one card, "Jace".
fn over(outcome: OutcomeView) -> Page {
    over_in(outcome, Tier::Baseline)
}

/// The same, drawn in `tier`.
fn over_in(outcome: OutcomeView, tier: Tier) -> Page {
    result_page(
        &over_update(outcome),
        tier,
        None,
        kit_ui::input::Window {
            size: WINDOW,
            ..Default::default()
        },
    )
}

fn result_page(
    update: &GameUpdate,
    tier: Tier,
    response: Option<FixtureMessage>,
    window: kit_ui::input::Window,
) -> Page {
    let mut messages = vec![FixtureMessage::game_update(update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    messages.extend(response);
    let mut page = Page::in_window(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        window,
    )
    .expect("the view can be read")
    .with_tier(tier);
    page.still();
    page
}

/// The just-ended game used by the result screen and the sideboard editor.
fn over_update(outcome: OutcomeView) -> GameUpdate {
    let mut builder = ViewBuilder::new();
    builder.card(ZoneName::Battlefield, Side::YOU, "Jace, the Mind Sculptor");
    builder.script(ScriptBuilder::reset().build());
    let mut update = builder.update();
    update.view.status = Status::Over { outcome };
    update
}

fn win(winner: Side, reason: LossReason, by: Option<Culprit>) -> OutcomeView {
    OutcomeView::Win {
        winner,
        reason,
        by,
        with: Vec::new(),
    }
}

fn texts(page: &mut Page) -> String {
    page.tree()
}

#[test]
fn the_title_is_the_webs_for_each_outcome() {
    for (outcome, title, why) in [
        (win(Side::YOU, LossReason::Life, None), "Victory", None),
        (win(Side::OPPONENT, LossReason::Life, None), "Defeat", None),
        (
            win(Side::OPPONENT, LossReason::Library, None),
            "Defeat",
            Some("Library"),
        ),
        (
            win(Side::YOU, LossReason::Concede, None),
            "Victory",
            Some("Conceded"),
        ),
        (OutcomeView::Draw, "Draw", None),
        (
            OutcomeView::Stalled {
                reason: Stall::Turns,
            },
            "Stalled",
            Some("too many turns"),
        ),
    ] {
        let mut page = over(outcome);
        let tree = texts(&mut page);
        assert!(tree.contains(&format!("\"{title}\"")), "{title}:\n{tree}");
        if let Some(why) = why {
            assert!(tree.contains(&format!("\"{why}\"")), "{why}:\n{tree}");
        }
    }
}

#[test]
fn the_button_opens_the_start_screen() {
    let mut page = over(win(Side::YOU, LossReason::Life, None));
    assert!(page.try_find("region \"game over\"").is_ok());
    page.press("button \"New Game\"");
    assert!(page.try_find("region \"game over\"").is_err());
    assert!(page.try_find("region \"start\"").is_ok(), "{}", page.tree());
}

#[test]
fn the_card_that_ended_the_game_is_shown_as_a_face() {
    let culprit = Culprit {
        name: "Jace, the Mind Sculptor".to_owned(),
        ability: None,
        text: None,
    };
    let mut page = over(win(Side::YOU, LossReason::Effect, Some(culprit)));
    let tree = page.tree();
    assert!(
        tree.contains("region \"Jace, the Mind Sculptor\""),
        "{tree}"
    );
    // Damage ends a game with no reason line, so a card there is not shown.
    let mut page = over(win(Side::YOU, LossReason::Life, None));
    assert!(!page.tree().contains("region \"Jace"));
}

#[test]
fn view_battlefield_puts_the_result_aside_and_back_brings_it_back() {
    let mut page = over(win(Side::OPPONENT, LossReason::Life, None));
    page.press("button \"View Battlefield\"");
    page.still();
    assert!(
        page.try_find("region \"game over\"").is_err(),
        "{}",
        page.tree()
    );
    assert!(
        page.frame().backdrop.is_none(),
        "the table is no longer blurred"
    );
    page.press("button \"Back to Defeat\"");
    page.still();
    assert!(
        page.try_find("region \"game over\"").is_ok(),
        "{}",
        page.tree()
    );
    assert!(page.frame().backdrop.is_some());
}

#[test]
fn the_result_blurs_and_darkens_what_is_drawn_under_it() {
    let mut page = over(win(Side::OPPONENT, LossReason::Life, None));
    let frame = page.frame();
    let backdrop = frame.backdrop.expect("the end screen filters the table");
    // The web's `.table-dimmed`: `blur(2.5px) brightness(0.68) saturate(0.85)`, at scale 1.
    assert!((backdrop.blur - 2.5).abs() < 1e-6, "{backdrop:?}");
    assert!((backdrop.color[0][0] - 0.68 * (0.213 + 0.787 * 0.85)).abs() < 1e-4);
    // The table and the flat layer's furniture lie under the filter, and the result over it.
    assert!(
        backdrop.at > frame.layer,
        "{backdrop:?} with the layer at {}",
        frame.layer
    );
    assert!((backdrop.at as usize) < frame.draws.len());
}

/// The kinds of the result banner's procedural effects in `page`'s present frame.
fn vfx_kinds(page: &mut Page) -> Vec<u16> {
    let frame = page.frame();
    frame
        .draws
        .iter()
        .filter(|draw| draw.is_vfx() && draw.uv[0] == Vfx::ResultBanner as u16)
        .map(|draw| draw.uv[0])
        .collect()
}

#[test]
fn the_result_banner_plays_for_two_seconds_in_the_winners_color() {
    // Arena's end-of-game display, `UrGalw_f35w` at 51:13.0 (victory) and 38:07.0 (defeat).
    for (winner, tint) in [
        (Side::YOU, [255, 196, 92, 255]),
        (Side::OPPONENT, [186, 92, 255, 255]),
    ] {
        let mut page = over_in(win(winner, LossReason::Life, None), Tier::Enhanced);
        let banner: Vec<_> = page
            .frame()
            .draws
            .iter()
            .filter(|draw| draw.is_vfx() && draw.uv[0] == Vfx::ResultBanner as u16)
            .map(|draw| draw.tint)
            .collect();
        assert_eq!(banner, [tint], "one banner for {winner:?}");
        page.step(Duration(1_000_000_000));
        assert_eq!(vfx_kinds(&mut page), [Vfx::ResultBanner as u16]);
        page.step(Duration(1_100_000_000));
        assert!(vfx_kinds(&mut page).is_empty(), "the banner ends");
    }
}

#[test]
fn only_a_win_or_a_loss_has_a_banner_and_putting_the_result_aside_hides_it() {
    for outcome in [
        OutcomeView::Draw,
        OutcomeView::Stalled {
            reason: Stall::Turns,
        },
    ] {
        let mut page = over_in(outcome, Tier::Enhanced);
        assert!(vfx_kinds(&mut page).is_empty());
    }
    let mut page = over_in(win(Side::YOU, LossReason::Life, None), Tier::Enhanced);
    page.press("button \"View Battlefield\"");
    assert!(vfx_kinds(&mut page).is_empty());
}

#[test]
fn the_baseline_tier_draws_the_banner_without_a_procedural_effect() {
    let mut page = over_in(win(Side::YOU, LossReason::Life, None), Tier::Baseline);
    assert!(vfx_kinds(&mut page).is_empty());
}

/// A page showing a game of four whose viewer has left it, while the others play on.
fn left_at_four() -> (Page, vellum_protocol::protocol::PlayerView) {
    let mut builder = ViewBuilder::new();
    builder.card(
        ZoneName::Battlefield,
        Side::OPPONENT,
        "Jace, the Mind Sculptor",
    );
    builder.script(ScriptBuilder::reset().build());
    let mut update = builder.update();
    let seat = update.view.players.you().clone();
    update.view.players.seats.push(seat.clone());
    update.view.players.seats.push(seat);
    update.view.players.you_mut().left = Some(LossReason::Life);
    update.view.status = Status::Thinking;
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        WINDOW,
    )
    .expect("the view can be read")
    .with_tier(Tier::Baseline);
    page.still();
    (page, update.view)
}

/// A viewer who has left a game of four sees the defeat with "Keep watching" and "Leave";
/// "Keep watching" clears it away, with no prompt, and the game ends on its own result screen.
#[test]
fn a_viewer_who_left_a_game_of_four_keeps_watching() {
    let (mut page, _) = left_at_four();
    let tree = texts(&mut page);
    assert!(tree.contains("\"Defeat\""), "{tree}");
    assert!(page.try_find("button \"Leave\"").is_ok(), "{tree}");
    page.press("button \"Keep watching\"");
    assert!(
        page.try_find("region \"game over\"").is_err(),
        "{}",
        page.tree()
    );
}

fn editor_break(opening: DeckSplit, deficit: u16) -> Box<MatchView> {
    Box::new(MatchView {
        match_id: MatchId(42),
        game_number: 1,
        phase: MatchPhase::Sideboarding,
        wins: MatchWins {
            you: 1,
            opponent: 0,
        },
        readiness: MatchReadiness {
            you: false,
            opponent: false,
        },
        last_result: Some(win(Side::YOU, LossReason::Life, None)),
        changes: Vec::new(),
        sideboard: Some(vellum_protocol::match_play::SideboardView {
            opening,
            constraints: SideboardConstraints {
                min_main: 60,
                max_sideboard: 15,
                basic_land_deficit: deficit,
            },
            locked: None,
        }),
        remaining_ms: None,
    })
}

fn done(editor: &mut FeatureSlot<GameOver>) -> SubmitSideboardRequest {
    let (_, effects) = editor.update(&Message::Done);
    let [Effect::Command(Command::SubmitSideboard(request))] = effects.as_slice() else {
        panic!("Done must emit one sideboard submission");
    };
    let request = request.clone();
    assert!(editor.update(&Message::Done).1.is_empty());
    request
}

#[test]
fn best_of_three_editor_moves_one_copy_and_preserves_edits_for_the_break() {
    let refused = Message::Submission(Err(
        vellum_protocol::match_play::SideboardError::Unavailable,
    ));
    let view = editor_break(
        DeckSplit {
            main: vec![(60, "Island".into())],
            sideboard: vec![(2, "Forest".into())],
        },
        0,
    );
    let mut editor = FeatureSlot::<GameOver>::default();
    assert!(editor.update(&Message::Match(view.clone())).0);
    assert_eq!(done(&mut editor).main, [(60, "Island".into())]);

    assert!(editor.update(&refused).0);
    let move_in = Message::MoveCopy {
        name: "Forest".into(),
        from: Pile::Sideboard,
    };
    assert!(editor.update(&move_in).0);
    let preview = editor.state().sideboard().unwrap().preview();
    assert_eq!((preview.main_count, preview.sideboard_count), (61, 1));
    assert_eq!(preview.split.sideboard, [(1, "Forest".into())]);

    editor.update(&Message::Shown(false));
    assert!(!editor.update(&Message::Match(view.clone())).0);
    editor.update(&Message::Shown(true));
    assert_eq!(
        done(&mut editor).main,
        [(1, "Forest".into()), (60, "Island".into())]
    );

    assert!(editor.update(&refused).0);
    let move_out = Message::MoveCopy {
        name: "Forest".into(),
        from: Pile::Main,
    };
    assert!(editor.update(&move_out).0);
    assert!(!editor.update(&move_out).0);
    assert_eq!(done(&mut editor).main, [(60, "Island".into())]);

    assert!(editor.update(&refused).0);
    assert!(editor.update(&move_in).0);
    let mut next = view;
    next.game_number = 2;
    assert!(editor.update(&Message::Match(next.clone())).0);
    let request = done(&mut editor);
    assert_eq!(request.completed_game, 2);
    assert_eq!(request.main, [(60, "Island".into())]);

    assert!(editor.update(&refused).0);
    assert!(editor.update(&move_in).0);
    next.match_id = MatchId(43);
    assert!(editor.update(&Message::Match(next)).0);
    let request = done(&mut editor);
    assert_eq!(request.match_id, MatchId(43));
    assert_eq!(request.main, [(60, "Island".into())]);
}

#[test]
fn best_of_three_editor_revises_exactly_two_basics_until_acknowledged() {
    let view = editor_break(
        DeckSplit {
            main: vec![(58, "Island".into())],
            sideboard: vec![],
        },
        2,
    );
    let mut editor = FeatureSlot::<GameOver>::default();
    editor.update(&Message::Match(view.clone()));
    assert_eq!(editor.state().sideboard().unwrap().basic_deficit(), 2);
    assert!(editor.update(&Message::Done).1.is_empty());

    let choose = |name: &str, add| Message::ChooseBasic {
        name: name.into(),
        add,
    };
    assert!(editor.update(&choose("Plains", true)).0);
    assert!(editor.update(&Message::Done).1.is_empty());
    assert!(editor.update(&choose("Forest", true)).0);
    assert!(!editor.update(&choose("Swamp", true)).0);
    assert!(editor.update(&choose("Plains", false)).0);
    assert!(editor.update(&Message::Done).1.is_empty());
    assert!(editor.update(&choose("Island", true)).0);

    let request = done(&mut editor);
    assert_eq!(request.match_id, MatchId(42));
    assert_eq!(request.completed_game, 1);
    assert_eq!(
        request.basic_additions,
        [(1, "Forest".into()), (1, "Island".into())]
    );
    assert_eq!(request.main, [(1, "Forest".into()), (59, "Island".into())]);

    let mut acknowledged = view.clone();
    let locked = DeckSplit {
        main: request.main,
        sideboard: vec![],
    };
    acknowledged.readiness.you = true;
    acknowledged.sideboard.as_mut().unwrap().locked = Some(locked.clone());
    assert!(editor.update(&Message::Match(acknowledged)).0);
    assert!(!editor.update(&Message::Match(view)).0);
    assert!(!editor.update(&choose("Forest", false)).0);
    assert!(
        !editor
            .update(&Message::MoveCopy {
                name: "Forest".into(),
                from: Pile::Main
            })
            .0
    );
    assert!(editor.update(&Message::Done).1.is_empty());
    let draft = editor.state().sideboard().unwrap();
    assert!(draft.waiting());
    assert_eq!(draft.locked(), Some(&locked));
}

fn break_page(view: MatchView, compact: bool, expected: Option<DeckSplit>) -> Page {
    use vellum_protocol::match_play::{SideboardAccepted, SideboardReply};
    let response = expected.map(|locked| {
        let main = locked.main.clone();
        let basic_additions = if view
            .sideboard
            .as_ref()
            .unwrap()
            .constraints
            .basic_land_deficit
            > 0
        {
            vec![(1, "Forest".into()), (1, "Swamp".into())]
        } else {
            vec![]
        };
        let request = SubmitSideboardRequest {
            match_id: view.match_id,
            completed_game: view.game_number,
            main,
            basic_additions,
        };
        let reply: SideboardReply = Ok(SideboardAccepted {
            match_id: view.match_id,
            completed_game: view.game_number,
            locked,
        });
        FixtureMessage::asked(vellum_protocol::ipc::SUBMIT_SIDEBOARD, &request, &reply)
    });
    let mut update = over_update(view.last_result.clone().expect("a finished game"));
    update.view.match_view = Some(view);
    let mut page = result_page(
        &update,
        Tier::Enhanced,
        response,
        kit_ui::input::Window {
            size: if compact {
                Size {
                    width: 393.0,
                    height: 759.0,
                }
            } else {
                WINDOW
            },
            size_class: Some(if compact {
                crate::COMPACT
            } else {
                crate::REGULAR
            }),
            ..Default::default()
        },
    );
    page.step(Duration(game_hud::screens::game_over::fx::DURATION));
    page
}

/// A deck's row for a card with colors marked on it (CR 207.5) says them after its name, and the
/// editor shows that card's face as it does an unmarked card's.
#[test]
fn best_of_three_editor_shows_the_face_of_a_card_with_marked_colors() {
    let tree = |row: &str| {
        let split = DeckSplit {
            main: vec![(60, "Island".into())],
            sideboard: vec![(1, row.into())],
        };
        break_page(*editor_break(split, 0), false, None).tree()
    };
    let (plain, marked) = (
        tree("Jace, the Mind Sculptor"),
        tree("Jace, the Mind Sculptor [WU]"),
    );
    assert!(marked.contains("[WU]"), "{marked}");
    assert_eq!(marked.replace(" [WU]", ""), plain);
}

#[test]
fn best_of_three_result_stories_show_the_score_and_open_new_game() {
    for (you, opponent, game, winner, title) in [
        (2, 0, 2, Side::YOU, "Match Victory"),
        (1, 2, 3, Side::OPPONENT, "Match Defeat"),
    ] {
        let outcome = win(winner, LossReason::Concede, None);
        let mut update = over_update(outcome.clone());
        update.view.match_view = Some(MatchView {
            match_id: MatchId(42),
            game_number: game,
            wins: MatchWins { you, opponent },
            phase: MatchPhase::Finished,
            readiness: MatchReadiness {
                you: false,
                opponent: false,
            },
            last_result: Some(outcome),
            changes: vec![],
            sideboard: None,
            remaining_ms: None,
        });
        for size in [
            WINDOW,
            Size {
                width: 393.0,
                height: 759.0,
            },
        ] {
            let mut page = result_page(
                &update,
                Tier::Enhanced,
                None,
                kit_ui::input::Window {
                    size,
                    ..Default::default()
                },
            );
            let text = texts(&mut page);
            assert!(text.contains(title), "{text}");
            assert!(text.contains(&format!("{you}–{opponent}")), "{text}");
            assert!(text.contains("New Game"), "{text}");
            assert!(!text.contains("sideboard editor"), "{text}");
            page.press("button \"New Game\"");
            page.find("region \"start\"");
        }
    }
}

#[test]
fn best_of_three_overflow_stories_preserve_the_draft_on_battlefield_return() {
    for compact in [false, true] {
        let mut view = editor_break(
            DeckSplit {
                main: vec![(59, "Island".into()), (1, "Serra Angel".into())],
                sideboard: vec![(15, "Forest".into())],
            },
            0,
        );
        view.remaining_ms = Some(127_000);
        view.changes.push(
            vellum_protocol::match_play::MatchChange::OwnershipTransfer {
                name: "Serra Angel".into(),
                from: Side::OPPONENT,
                to: Side::YOU,
            },
        );
        let mut page = break_page(
            *view,
            compact,
            Some(DeckSplit {
                main: vec![(1, "Forest".into()), (59, "Island".into())],
                sideboard: vec![(14, "Forest".into()), (1, "Serra Angel".into())],
            }),
        );
        page.press("button \"Serra Angel\"");
        let tree = page.tree();
        for label in [
            "You win Serra Angel",
            "2:07",
            "You  1",
            "Opponent  0",
            "Sideboard 16/15",
            "x15",
            "Main deck 59/60",
            "at least 60",
        ] {
            assert!(tree.contains(label), "{label}: {tree}");
        }
        assert!(!tree.contains("New Game"));
        assert!(
            page.find("button \"Done\"")
                .state
                .has(kit_frame::frame::StateBits::DISABLED)
        );
        page.press("button \"Forest\"");
        page.press("button \"View Battlefield\"");
        assert!(!page.tree().contains("sideboard editor"));
        page.press("button \"Return to Sideboard\"");
        let tree = page.tree();
        assert!(
            tree.contains("Main deck 60/60") && tree.contains("Sideboard 15/15"),
            "{tree}"
        );
        page.press("button \"Done\"");
    }
}

#[test]
fn best_of_three_short_pool_stories_submit_and_wait() {
    let view = editor_break(
        DeckSplit {
            main: vec![(58, "Island".into())],
            sideboard: vec![],
        },
        2,
    );
    for compact in [false, true] {
        let mut page = break_page(
            *view.clone(),
            compact,
            Some(DeckSplit {
                main: vec![
                    (1, "Forest".into()),
                    (58, "Island".into()),
                    (1, "Swamp".into()),
                ],
                sideboard: vec![],
            }),
        );
        for button in ["Plains", "Forest", "Remove Plains", "Swamp"] {
            page.press(&format!("button \"{button}\""));
        }
        let tree = page.tree();
        assert!(
            tree.contains("Main deck 60/60") && tree.contains("Match lands 2/2"),
            "{tree}"
        );
        page.press("button \"Done\"");
        page.still();
        let tree = page.tree();
        assert!(
            tree.contains("Waiting on Your Opponent")
                && !tree.contains("New Game")
                && !tree.contains("button \"Done\""),
            "{tree}"
        );
    }
}

fn center(page: &mut Page, name: &str) -> Vec2 {
    let frame = page.frame();
    let node = frame
        .resolved
        .iter()
        .find(|node| frame.name(node.name) == name)
        .unwrap_or_else(|| panic!("missing {name}"));
    (node.corners[0] + node.corners[2]) * 0.5
}

fn point(page: &mut Page, kind: PointerKind, id: u8, phase: PointerPhase, position: Vec2) {
    page.give_input(app_client::Input::Device(Device::Pointer(Pointer {
        kind,
        id,
        phase,
        position,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
}

#[test]
fn best_of_three_drag_stories_move_one_copy_into_empty_space_and_back() {
    use PointerPhase::{Cancel, Down, Move, Up};
    for (compact, kind, tier) in [
        (false, PointerKind::Mouse, Tier::Baseline),
        (true, PointerKind::Touch, Tier::Enhanced),
    ] {
        let split = DeckSplit {
            main: vec![(60, "Island".into())],
            sideboard: vec![],
        };
        let mut view = editor_break(split.clone(), 0);
        view.game_number = 2;
        view.last_result = Some(OutcomeView::Draw);
        let mut page = break_page(*view, compact, Some(split)).with_tier(tier);
        page.still();
        let main = center(&mut page, "Island");
        let side = center(&mut page, "sideboard");
        for (end, at) in [(Cancel, side), (Up, Vec2::ZERO), (Up, main)] {
            point(&mut page, kind, 0, Down, main);
            point(&mut page, kind, 0, Move, side);
            assert!(page.tree().contains("carried copy"));
            point(&mut page, kind, 0, end, at);
            point(&mut page, kind, 0, Up, side);
            assert!(page.tree().contains("Main deck 60/60"));
        }
        point(&mut page, kind, 0, Down, main);
        point(&mut page, kind, 0, Move, side);
        page.key(KeyCode::Escape);
        point(&mut page, kind, 0, Up, side);
        assert!(page.tree().contains("Main deck 60/60"));
        if compact {
            point(&mut page, kind, 0, Down, main);
            page.step(Duration::from_millis(300));
            assert!(page.tree().contains("inspected copy"), "{}", page.tree());
            point(&mut page, kind, 0, Up, main);
            assert!(!page.tree().contains("inspected copy"));
            point(&mut page, kind, 0, Down, main);
            point(&mut page, kind, 0, Move, side);
            point(&mut page, kind, 1, Down, main);
            point(&mut page, kind, 1, Up, main);
            point(&mut page, kind, 0, Up, side);
            assert!(page.tree().contains("Main deck 60/60"));
        }
        point(&mut page, kind, 0, Down, main);
        point(&mut page, kind, 0, Move, side);
        point(&mut page, kind, 0, Up, side);
        assert!(page.tree().contains("Main deck 59/60"), "{}", page.tree());
        let copy = center(&mut page, "Island");
        assert!(copy.y < main.y);
        point(&mut page, kind, 0, Down, copy);
        point(&mut page, kind, 0, Move, main);
        point(&mut page, kind, 0, Up, main);
        assert!(page.tree().contains("Main deck 60/60"));
        page.key(KeyCode::Tab);
        page.key_to(KeyCode::Tab, "Island");
        page.key(KeyCode::Enter);
        assert!(page.tree().contains("Main deck 59/60"));
        let copy = center(&mut page, "Island");
        point(&mut page, kind, 0, Down, copy);
        point(&mut page, kind, 0, Up, copy);
        assert!(page.tree().contains("Main deck 60/60"));
        page.key(KeyCode::Tab);
        page.key_to(KeyCode::Tab, "Done");
        page.key(KeyCode::Enter);
        page.still();
        assert!(page.tree().contains("Waiting on Your Opponent"));
    }
}

#[test]
fn best_of_three_drag_scroll_or_hold_in_a_tall_column() {
    use PointerPhase::{Down, Move, Up};
    let kind = PointerKind::Touch;
    let split = DeckSplit {
        main: ["Forest", "Island", "Mountain", "Plains", "Swamp", "Wastes"]
            .into_iter()
            .map(|name| (10, name.to_owned()))
            .collect(),
        sideboard: vec![],
    };
    let mut page = break_page(*editor_break(split, 0), true, None);
    let start = center(&mut page, "Island");
    let end = start - Vec2::Y * 48.0;
    point(&mut page, kind, 0, Down, start);
    point(&mut page, kind, 0, Move, end);
    assert!(center(&mut page, "Island").y < start.y);
    point(&mut page, kind, 0, Up, end);
    page.still();
    assert!(page.tree().contains("Main deck 60/60"));

    let start = center(&mut page, "Swamp");
    let side = center(&mut page, "sideboard");
    point(&mut page, kind, 0, Down, start);
    page.step(Duration::from_millis(300));
    assert!(page.tree().contains("inspected copy"), "{}", page.tree());
    point(&mut page, kind, 0, Move, side);
    point(&mut page, kind, 0, Up, side);
    assert!(page.tree().contains("Main deck 59/60"));
}

#[test]
fn best_of_three_drag_release_cannot_edit_the_next_break() {
    use PointerPhase::{Down, Move, Up};
    let kind = PointerKind::Mouse;
    let mut view = editor_break(
        DeckSplit {
            main: vec![(60, "Island".into())],
            sideboard: vec![],
        },
        0,
    );
    let mut page = break_page(*view.clone(), false, None);
    let main = center(&mut page, "Island");
    let side = center(&mut page, "sideboard");
    point(&mut page, kind, 0, Down, main);
    point(&mut page, kind, 0, Move, side);
    view.game_number += 1;
    let mut update = over_update(win(Side::YOU, LossReason::Life, None));
    update.view.match_view = Some(*view);
    page.give_input(app_client::Input::Update(Box::new(update)));
    page.still();
    assert!(!page.tree().contains("carried copy"));
    point(&mut page, kind, 0, Up, side);
    assert!(page.tree().contains("Main deck 60/60"));
}
