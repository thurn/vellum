//! Curator of Destinies' two prompts: its controller separates cards into a face-down pile and a
//! face-up pile, and an opponent chooses one of the two.

use app_client::driver::{Duration, Page, Recording};
use app_client::{Client, Input};
use kit_frame::frame::{Frame, Resolved, Role, StateBits};
use kit_scene::hit::bounds;
use kit_ui::input::{KeyCode, Size};
use vellum_card_records::{TokenMakers, fixture_message};
use vellum_messages::Msg;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::prompt::{
    ButtonId, Click, Marked, Pile, PlaceName, PromptView, Purpose, ShapeBody,
};
use vellum_protocol::protocol::{DesignationView, Facing, ObjectId, Side, Status, ZoneName};
use vellum_protocol::script::{Mark, Subject};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

use super::flat_layer::client;
use super::prompts::{button, deciding, press, prompt, send_key};

const MS: u64 = 1_000_000;

fn pile(label: &str, cards: &[ObjectId], face_down: bool, closed: bool) -> Pile {
    Pile {
        label: Msg::literal(label.to_owned()),
        place: None,
        cards: cards.to_vec(),
        exactly: None,
        closed,
        face_down,
    }
}

fn drawn(frame: &Frame, slot: ObjectId) -> Resolved {
    *(frame.resolved.iter())
        .find(|element| element.role == Role::Card && element.id.0 == u32::from(slot.0))
        .expect("the card is drawn")
}

fn named(frame: &Frame, role: Role, name: &str) -> Resolved {
    *(frame.resolved.iter())
        .find(|element| element.role == role && frame.name(element.name) == name)
        .unwrap_or_else(|| panic!("no {name}"))
}

/// The prompt that offers two of the opponent's cards face down and `up` face up, once it is
/// settled, with the slots of both piles.
fn choosing(up: usize) -> (Client, Vec<ObjectId>, Vec<ObjectId>) {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let mut hidden = Vec::new();
    for _ in 0..2 {
        let card = builder.card(ZoneName::Library, Side::OPPONENT, "Island");
        card.name = None;
        card.facing = Facing::Down;
        hidden.push(card.slot);
    }
    let mut shown = Vec::new();
    for _ in 0..up {
        let card = builder.card(ZoneName::Library, Side::OPPONENT, "Plains");
        card.name = Some("Plains".to_owned());
        card.facing = Facing::Up;
        shown.push(card.slot);
    }
    let body = ShapeBody::Mode {
        about: hidden.clone(),
        piles: vec![
            pile("Pile 1", &hidden, true, true),
            pile("Pile 2", &shown, false, true),
        ],
        selection: None,
        displays: Vec::new(),
    };
    let buttons = [0, 1].map(|index| button(ButtonId::Option { index }, "Choose", true, true));
    let asks = prompt(Purpose::ChoosePile, "Select a pile", buttons.to_vec(), body);
    let mut client = client();
    client.handle(Input::Update(Box::new(builder.update())));
    client.frame(0);
    client.handle(deciding(&builder, asks, Vec::new()));
    client.frame(MS);
    client.frame(5_000 * MS);
    client.frame(10_000 * MS);
    (client, hidden, shown)
}

/// The face-down pile shows card backs that take no pointer, so nothing on screen says what they
/// are. Each pile has its own "Choose" under it, and Space chooses neither.
#[test]
fn each_pile_is_chosen_with_the_button_under_it() {
    for up in [3, 0] {
        let (mut client, hidden, shown) = choosing(up);
        assert_eq!(
            send_key(&mut client, KeyCode::Space),
            None,
            "no key chooses a pile"
        );
        let frame = client.frame(10_001 * MS);
        for &slot in &hidden {
            let card = drawn(frame, slot);
            assert!(card.state.has(StateBits::FACE_DOWN | StateBits::SHOWN));
            assert!(!card.interactive, "a card of a closed face-down pile");
            assert_eq!(frame.name(card.name), "");
        }
        for &slot in &shown {
            assert!(!drawn(frame, slot).state.has(StateBits::FACE_DOWN));
        }
        for (index, option) in [(1, 0), (2, 1)] {
            let choose = named(
                client.frame(10_002 * MS),
                Role::Button,
                &format!("choose pile {index}"),
            );
            let edge = named(
                client.frame(10_002 * MS),
                Role::Region,
                &format!("pile {index}"),
            );
            let (choose, edge) = (bounds(&choose), bounds(&edge));
            assert!(choose.y >= edge.bottom(), "{choose:?} is under {edge:?}");
            assert!((choose.centre().x - edge.centre().x).abs() < 1.0);
            if option == 1 {
                assert_eq!(
                    press(&mut client, choose.centre()),
                    Some(Click::Button {
                        button: ButtonId::Option { index: 1 }
                    })
                );
            }
        }
    }
}

/// The prompt that separates three cards of the viewer's library, the first face down already.
fn separating(builder: &mut ViewBuilder) -> (PromptView, Vec<ObjectId>) {
    let cards: Vec<ObjectId> = ["Island", "Plains", "Swamp"]
        .map(|name| {
            let card = builder.card(ZoneName::Library, Side::YOU, name);
            card.name = Some(name.to_owned());
            card.facing = Facing::Up;
            card.private = true;
            card.slot
        })
        .to_vec();
    let body = ShapeBody::Split {
        piles: vec![
            pile("", &cards[..1], true, false),
            pile("", &cards[1..], false, false),
        ],
    };
    let done = button(ButtonId::Confirm, "Done", true, true);
    let mut asks = prompt(
        Purpose::Separate,
        "Divide Cards Into Piles",
        vec![done],
        body,
    );
    asks.marks = (cards.iter())
        .map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .collect();
    (asks, cards)
}

/// The face-down pile's box is over the other. Its card shows its back, and still takes a click
/// that puts it back into the face-up pile.
#[test]
fn a_card_put_into_the_face_down_pile_can_be_taken_out_again() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let (asks, cards) = separating(&mut builder);
    let mut client = client();
    client.handle(Input::Update(Box::new(builder.update())));
    client.frame(0);
    client.handle(deciding(&builder, asks, Vec::new()));
    client.frame(MS);
    client.frame(5_000 * MS);
    let frame = client.frame(10_000 * MS);
    let (top, bottom) = (
        named(frame, Role::Region, "pile 1"),
        named(frame, Role::Region, "pile 2"),
    );
    assert!(bounds(&top).bottom() <= bounds(&bottom).y);
    let down = drawn(frame, cards[0]);
    assert!(down.state.has(StateBits::FACE_DOWN) && down.interactive);
    assert!(!drawn(frame, cards[1]).state.has(StateBits::FACE_DOWN));
    assert_eq!(
        press(&mut client, bounds(&down).centre()),
        Some(Click::On {
            on: Subject::Object { slot: cards[0] }
        })
    );
}

/// The pointer over a card its player turned face down shows the face, with the note that only
/// they can see it.
#[test]
fn pointing_at_a_card_in_the_face_down_pile_shows_its_face_to_its_owner() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let (asks, cards) = separating(&mut builder);
    let Input::Update(update) = deciding(&builder, asks, Vec::new()) else {
        unreachable!("a decision is an update");
    };
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        Size {
            width: 1600.0,
            height: 900.0,
        },
    )
    .expect("the view can be read");
    page.still();
    page.hover(&format!("card #{}", cards[0].0));
    page.step(Duration::from_millis(16));
    page.find("region \"Island, inspected\"");
    page.find("text \"Private Information\"");
}

/// Seven identical lands ordinarily share a pile. Each one must take its own click.
#[test]
fn separating_permanents_keeps_each_land_on_the_table() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let cards: Vec<_> = (0..7)
        .map(|_| {
            builder
                .card(ZoneName::Battlefield, Side::OPPONENT, "Island")
                .slot
        })
        .collect();
    let mut asks = prompt(
        Purpose::SeparateRevealed,
        "Separate the marked permanents into two piles.",
        vec![button(ButtonId::Confirm, "Submit", true, true)],
        ShapeBody::Split {
            piles: vec![
                pile("Pile 1", &cards, false, false),
                pile("Pile 2", &[], false, false),
            ],
        },
    );
    asks.from = Some(vellum_protocol::prompt::Lies {
        zone: ZoneName::Battlefield,
        player: Side::OPPONENT,
    });
    asks.marks = cards
        .iter()
        .map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .collect();
    assert!(game_hud::prompts::Piles::of(&asks).is_none());
    let mut client = client();
    client.handle(deciding(&builder, asks, Vec::new()));
    client.frame(0);
    client.frame(5_000 * MS);
    let frame = client.frame(10_000 * MS);
    let lands: Vec<_> = cards.iter().map(|&slot| drawn(frame, slot)).collect();
    assert!(lands.iter().all(|land| land.count == 1));
    assert_eq!(
        press(&mut client, bounds(&lands[2]).centre()),
        Some(Click::On {
            on: Subject::Object { slot: cards[2] }
        })
    );
}

/// Putting the left and right chooser aside lets the player inspect the attacker the choice is for.
#[test]
fn battlefield_view_keeps_the_attacker_marked_during_a_pile_choice() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let attacker = builder
        .card(ZoneName::Battlefield, Side::YOU, "Grizzly Bears")
        .slot;
    let blocker = builder
        .card(ZoneName::Battlefield, Side::OPPONENT, "Hill Giant")
        .slot;
    let mut left = pile("", &[], false, true);
    left.place = Some(PlaceName::LeftPile);
    let mut right = pile("", &[blocker], false, true);
    right.place = Some(PlaceName::RightPile);
    let mut asks = prompt(
        Purpose::ChooseRevealedPile,
        "Choose left or right for Grizzly Bears.",
        vec![
            button(ButtonId::Option { index: 0 }, "Left", true, true),
            button(ButtonId::Option { index: 1 }, "Right", true, true),
        ],
        ShapeBody::Mode {
            about: Vec::new(),
            piles: vec![left, right],
            selection: None,
            displays: Vec::new(),
        },
    );
    asks.marks = vec![Marked {
        on: Subject::Object { slot: attacker },
        mark: Mark::Selected,
    }];

    let mut client = client();
    client.handle(deciding(&builder, asks, Vec::new()));
    client.frame(0);
    client.frame(5_000 * MS);
    let frame = client.frame(10_000 * MS);
    assert!(drawn(frame, attacker).state.has(StateBits::SELECTED));
    let held = bounds(&drawn(frame, blocker));
    let show_table = bounds(&named(frame, Role::Button, "View Battlefield"));
    assert_eq!(press(&mut client, show_table.centre()), None);

    client.frame(15_000 * MS);
    let frame = client.frame(20_000 * MS);
    assert!(drawn(frame, attacker).state.has(StateBits::SELECTED));
    assert_ne!(bounds(&drawn(frame, blocker)), held);
    assert!(!frame.resolved.iter().any(|element| {
        element.role == Role::Button && frame.name(element.name) == "choose pile 1"
    }));

    let show_piles = bounds(&named(frame, Role::Button, "View Browser"));
    assert_eq!(press(&mut client, show_piles.centre()), None);
    client.frame(25_000 * MS);
    let frame = client.frame(30_000 * MS);
    assert!(drawn(frame, attacker).state.has(StateBits::SELECTED));
    assert!(named(frame, Role::Button, "choose pile 1").interactive);
    assert!(named(frame, Role::Button, "choose pile 2").interactive);
}

/// Another player is choosing between the piles, so nothing asks the viewer anything. The
/// numbers on the permanents are all that says how they were separated.
#[test]
fn a_waiting_player_sees_the_number_of_each_permanents_pile() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let cards = ["Grizzly Bears", "Hill Giant"].map(|name| {
        builder
            .card(ZoneName::Battlefield, Side::OPPONENT, name)
            .slot
    });
    let mut update = builder.update();
    update.view.status = Status::WaitingForHuman;
    update.view.waiting_for = Some(Side::OPPONENT);
    for object in &mut update.view.objects {
        if let Some(i) = cards.iter().position(|&slot| slot == object.slot) {
            object
                .designations
                .push(DesignationView::PileChoice { first: i == 0 });
        }
    }
    let mut client = client();
    client.handle(Input::Update(Box::new(update)));
    client.frame(0);
    client.frame(5_000 * MS);
    let frame = client.frame(10_000 * MS);
    for (slot, number) in cards.into_iter().zip(["1", "2"]) {
        let card = bounds(&drawn(frame, slot));
        assert!(
            frame.resolved.iter().any(|element| {
                element.role == Role::Text
                    && frame.name(element.name) == number
                    && card.contains(bounds(element).centre())
            }),
            "no {number} on its permanent"
        );
    }
}
