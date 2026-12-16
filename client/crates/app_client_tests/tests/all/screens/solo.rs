//! The menu and its session commands. A frame check cannot observe a second
//! request, the contents of a restored draft or the session being conceded.

use super::{OPPONENT_DECK, OWN_DECK, START, agents, page, replies, request};
use app_client::Input;
use app_client::command::Reply;
use app_client::driver::{OPEN, Page};
use app_screens::screens::Screen;
use app_screens::screens::start::Message;
use kit_frame::frame::StateBits;
use kit_ui::element::Action;
use kit_ui::input::{Insets, KeyCode, Nav, Size, Window};
use vellum_messages::Msg;
use vellum_protocol::ipc::{CONCEDE, ConcedeRequest, FixtureMessage, LIST_AGENTS, START_GAME};
use vellum_protocol::protocol::Status;
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};
use vellum_protocol::{SessionError, SessionId, StartRequest};

const SEED: &str = "field \"seed\"";

pub(super) fn home(answers: Vec<FixtureMessage>) -> Page {
    let mut messages = vec![
        FixtureMessage::response(LIST_AGENTS, &agents()),
        FixtureMessage::Event {
            event: OPEN.to_owned(),
            payload: "amethyst".into(),
        },
    ];
    messages.extend(answers);
    page(messages)
}

fn setup(answers: Vec<FixtureMessage>) -> Page {
    let mut page = home(answers);
    page.press("button \"Single Player\"");
    page.still();
    page
}

/// The deck screen of the format whose button on the format selector is named `format`.
fn deck_screen(answers: Vec<FixtureMessage>, format: &str) -> Page {
    let mut page = setup(answers);
    page.press(&format!("button \"{format}\""));
    page.still();
    page
}

fn fair() -> StartRequest {
    StartRequest {
        fair: true,
        ..request("random")
    }
}

#[test]
fn single_player_starts_once_with_calibrated_effort_and_waits_for_the_deal() {
    let expected = StartRequest {
        work: Some(6_000_000),
        ..fair()
    };
    let mut page = deck_screen(
        vec![FixtureMessage::asked(START_GAME, &expected, &())],
        "Constructed",
    );
    page.give_input(Input::Calibrated {
        level: 15,
        brand: "Test CPU".into(),
        cores: 8,
    });
    page.still();
    page.find("text \"6M\"");
    assert!(page.try_find(SEED).is_err());
    page.press(START);
    page.still();
    page.nav(Nav::Cancel);
    page.key(KeyCode::Enter);
    page.still();
    assert!(
        page.find("button \"Dealing…\"")
            .states()
            .has(StateBits::DISABLED)
    );
    assert_eq!(replies(&page), 1);
}

#[test]
fn only_commander_decks_and_one_to_five_opponents_are_offered() {
    for count in 1..=5 {
        let expected = StartRequest {
            format: Some("commander".to_owned()),
            deck: "commander-urza".to_owned(),
            opponent_deck: None,
            opponents: Some(count),
            ..fair()
        };
        let mut page = setup(vec![FixtureMessage::asked(START_GAME, &expected, &())]);
        page.press("button \"Commander\"");
        page.still();
        assert!(page.try_find(OPPONENT_DECK).is_err());
        page.press(OWN_DECK);
        page.still();
        for name in ["Random", "Dandân", "Dimir Hogaak"] {
            assert!(page.try_find(&format!("menuitem \"{name}\"")).is_err());
        }
        page.press("menuitem \"Urza\"");
        page.still();
        page.press(&format!("button \"{count}\""));
        page.press(START);
        page.still();
        assert_eq!(replies(&page), 1);
    }
}

#[test]
fn dandan_and_constructed_deck_screens_begin_a_game() {
    let dandan = StartRequest {
        deck: "forgetful-fish".to_owned(),
        opponent_deck: None,
        ..request("random")
    };
    for (format, expected) in [("Dandân", dandan), ("Constructed", request("random"))] {
        let mut page = deck_screen(
            vec![FixtureMessage::asked(START_GAME, &expected, &())],
            format,
        );
        // The shared deck is a format of its own, never a constructed deck.
        if format == "Constructed" {
            for dropdown in [OWN_DECK, OPPONENT_DECK] {
                page.press(dropdown);
                page.still();
                for name in ["Dandân", "Urza"] {
                    assert!(page.try_find(&format!("menuitem \"{name}\"")).is_err());
                }
                page.nav(Nav::Cancel);
                page.still();
            }
        } else {
            assert!(page.try_find(OWN_DECK).is_err());
        }
        page.press("toggle \"Fair deal\"");
        page.still();
        page.press(START);
        page.still();
        assert_eq!(replies(&page), 1, "{format}");
        assert_eq!(page.client_mut().screen(), Screen::Game, "{format}");
    }
}

#[test]
fn draft_opens_a_page_with_no_game_and_back_returns_to_the_formats() {
    let mut page = setup(Vec::new());
    page.press("button \"Draft\"");
    page.still();
    page.find("text \"Draft is coming soon.\"");
    assert!(page.try_find(START).is_err());
    page.nav(Nav::Cancel);
    page.still();
    assert_eq!(page.client_mut().handoff()["focus"], "Draft");
    assert_eq!(
        page.client_mut().handoff()["menu"]["route"],
        "single-player"
    );
}

#[test]
fn a_given_seed_and_the_fair_deal_survive_a_refusal() {
    for fair_deal in [true, false] {
        let expected = StartRequest {
            deck: "forgetful-fish".to_owned(),
            opponent_deck: None,
            seed: Some(1234),
            fair: fair_deal,
            ..fair()
        };
        let mut page = deck_screen(
            vec![FixtureMessage::asked(START_GAME, &expected, &())],
            "Dandân",
        );
        // The screen shows no seed: a test or an agent gives it as the command line would.
        page.client_mut()
            .dispatch(&Action::new(Message::Seed("1234".to_owned())));
        assert!(page.try_find(SEED).is_err());
        if !fair_deal {
            page.press("toggle \"Fair deal\"");
        }
        page.still();
        page.press(START);
        page.still();
        assert_eq!(replies(&page), 1);
        page.give_input(Input::Reply(Reply::Started(Err(SessionError::Deck {
            reason: Msg::error_cause("a deck does not fit".to_owned()),
        }))));
        page.still();
        assert!(page.tree().contains("The game could not start."));
        assert!(!page.find(START).states().has(StateBits::DISABLED));
        assert_eq!(page.client_mut().handoff()["start"]["seed"], "1234");
        assert_eq!(page.client_mut().handoff()["menu"]["route"], "dandan");
        assert_eq!(
            page.find("toggle \"Fair deal\"")
                .states()
                .has(StateBits::SELECTED),
            fair_deal
        );
    }
}

#[test]
fn a_restored_seed_that_is_not_a_number_deals_from_the_clock() {
    let mut page = home(vec![FixtureMessage::asked(START_GAME, &fair(), &())]);
    page.client_mut()
        .apply_handoff(&serde_json::json!({"start":{
            "seed":"4294967296", "deck":"commander-urza", "opponentDeck":"forgetful-fish"
        }}));
    page.still();
    assert_eq!(page.client_mut().handoff()["start"]["deck"], "random");
    assert_eq!(
        page.client_mut().handoff()["start"]["opponentDeck"],
        "random"
    );
    assert!(!page.find(START).states().has(StateBits::DISABLED));
    page.press(START);
    page.still();
    assert_eq!(replies(&page), 1);
}

#[test]
fn cancelling_replacement_requires_a_new_confirmation_before_conceding() {
    let mut page = deck_screen(
        vec![
            FixtureMessage::asked(START_GAME, &fair(), &()),
            FixtureMessage::asked(
                CONCEDE,
                &ConcedeRequest {
                    session: SessionId(1),
                },
                &(),
            ),
            FixtureMessage::asked(START_GAME, &fair(), &()),
        ],
        "Constructed",
    );
    page.press(START);
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    let mut update = view.update();
    update.view.status = Status::Thinking;
    page.give_input(Input::Update(Box::new(update)));
    page.still();
    for back in [Some(Nav::Cancel), None] {
        assert_eq!(page.client_mut().screen(), Screen::Game);
        page.client_mut()
            .dispatch(&Action::new(Message::Open(Screen::Start)));
        page.still();
        // A game in progress reopens the format selector.
        page.press("button \"Constructed\"");
        page.still();
        page.press("button \"New Game\"");
        page.still();
        page.find("button \"Concede & Start\"");
        assert_eq!(page.client_mut().handoff()["focus"], "Return to Game");
        if let Some(nav) = back {
            page.nav(nav);
        } else {
            page.press("button \"Return to Game\"");
        }
        page.still();
        assert_eq!(replies(&page), 1);
    }
    page.client_mut()
        .dispatch(&Action::new(Message::Open(Screen::Start)));
    page.still();
    page.press("button \"Constructed\"");
    page.still();
    page.press("button \"New Game\"");
    page.still();
    page.press("button \"Concede & Start\"");
    page.still();
    assert_eq!(replies(&page), 3);
}

#[test]
fn large_text_in_a_short_window_leaves_start_within_reach_after_the_commander_count() {
    use app_client::settings::FontScale;
    let mut page = home(Vec::new()).with_font_scale(FontScale::Percent150);
    page.resize(Window {
        size: Size {
            width: 780.0,
            height: 360.0,
        },
        safe_area: Insets {
            left: 44.0,
            bottom: 21.0,
            ..Insets::default()
        },
        scale: 1.0,
        size_class: None,
    });
    page.still();
    page.nav(Nav::Confirm);
    page.still();
    for _ in 0..3 {
        page.nav(Nav::Down);
    }
    page.nav(Nav::Confirm);
    page.still();
    assert_eq!(page.client_mut().handoff()["start"]["commanderGame"], true);
    for _ in 0..8 {
        page.nav(Nav::Down);
        page.still();
    }
    let start = page.find(START).rect();
    let area = page.find("region \"menu body\"").rect();
    assert!(start.y >= area.y && start.y + start.height <= area.y + area.height);
    assert_eq!(page.client_mut().handoff()["focus"], "Start");
    assert!(!page.find(START).states().has(StateBits::DISABLED));
}
