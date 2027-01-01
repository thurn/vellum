//! The back face that the inspector shows beside a front face that can transform.

use app_client::Input;
use app_client::driver::{Page, Recording};
use app_client::stories;
use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_frame::frame::{Role, StateBits};
use kit_probe::agent::{Context, reachable::reachable, text_overlap::text_overlap};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Button, Insets, Modifiers, Pointer, PointerKind, PointerPhase, Size};
use vellum_card_records::{TokenMakers, card_records_among, fixture_message};
use vellum_messages::Msg;
use vellum_protocol::ipc::FixtureMessage;
use vellum_protocol::prompt::{
    ButtonId, ButtonKind, Marked, Pile, PlaceName, PromptButton, Purpose, ShapeBody,
};
use vellum_protocol::protocol::{
    Candidate, CandidateView, CardType, DecisionView, Kind, ObjectId, Side, Status, ZoneName,
};
use vellum_protocol::script::{Mark, Subject};
use vellum_protocol::testing;
use vellum_protocol::{DecisionId, GameUpdate};

use crate::common::MS;
use crate::inspect::{hover, page, page_sized, table};
use crate::notices::{client, scripted, turn};

const BACK: &str = "region \"Transforms Into: Consuming Sepulcher\"";

fn context(size: Size) -> Context {
    Context {
        size_class: crate::REGULAR,
        checks: crate::test_data::data()
            .profiles
            .for_size_class(crate::REGULAR)
            .checks,
        audit: crate::test_data::data().audit,
        size,
        safe_area: Insets::default(),
        at: 0,
    }
}

/// The generic checks see that the panels fit, not which face stands beside which. A modal
/// double-faced card does not transform, so it has no second panel.
#[test]
fn a_front_face_that_can_transform_shows_the_back_face_beside_it() {
    let mut view = table();
    let blade = view.card(ZoneName::Battlefield, Side::YOU, "Tithing Blade");
    blade.types = vec![CardType::Artifact];
    blade.other_face = Some("Consuming Sepulcher".to_owned());
    let blade = blade.slot;
    let held = view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
    held.other_face = Some("Consuming Sepulcher".to_owned());
    let held = held.slot;
    let modal = view.card(ZoneName::Battlefield, Side::YOU, "Fell the Profane");
    modal.types = vec![CardType::Creature];
    modal.other_face = Some("Fell Mire".to_owned());
    let modal = modal.slot;
    let mut page = page(&view);
    for slot in [blade, held] {
        hover(&mut page, &format!("card #{}", slot.0));
        page.still();
        page.find(BACK);
        page.find("text \"Transforms Into\"");
    }
    hover(&mut page, &format!("card #{}", modal.0));
    page.find("region \"Fell the Profane, inspected\"");
    assert!(page.try_find("text \"Transforms Into\"").is_err());
}

/// The hand fan stands under the phase stops and the viewer's life, where a back face on the
/// card's bottom edge would hide some of the stops and print over the life. A short hand stands
/// near the middle of the window and a long one reaches further out.
#[test]
fn the_back_face_of_a_hand_card_hides_no_phase_stop_or_life() {
    for held in 1..=8 {
        hover_each_of_a_hand(held);
    }
}

fn hover_each_of_a_hand(count: usize) {
    let mut view = table();
    let held: Vec<_> = (0..count)
        .map(|_| {
            let card = view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
            card.other_face = Some("Consuming Sepulcher".to_owned());
            card.slot
        })
        .collect();
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = page_sized(&view, size);
    for slot in held {
        hover(&mut page, &format!("card #{}", slot.0));
        page.still();
        page.find(BACK);
        let context = context(size);
        let mut faults = reachable(page.frame(), &context);
        faults.extend(text_overlap(page.frame(), &context));
        assert!(
            faults.is_empty(),
            "{count} held, card #{}: {faults:?}",
            slot.0
        );
    }
}

/// The turn banner stands down for the back face from the first frame that shows it. The panel
/// follows the card by an anchor, which a later pass of the same frame places, so the banner
/// once crossed it for one frame. A page draws only settled frames, so this steps a client.
#[test]
fn the_turn_banner_never_crosses_the_back_face() {
    let mut target = None;
    let [start, after] = scripted(vec![vec![turn(Side::OPPONENT)]], |update| {
        let card = (update.view.objects.iter_mut())
            .filter(|object| object.zone == ZoneName::Hand && object.owner == Side::YOU)
            // Near enough the middle that its back face rises above the phase stops.
            .nth(1)
            .expect("a second card in hand");
        card.name = Some("Tithing Blade".to_owned());
        card.other_face = Some("Consuming Sepulcher".to_owned());
        target = Some(card.slot);
    });
    let (mut client, steps) = client([start, after]);
    client.handle(Input::Cards(Box::new(card_records_among(
        ["Tithing Blade", "Consuming Sepulcher"],
        TokenMakers::NONE,
    ))));
    let slot = target.expect("the held card");
    let (from, to) = steps[0];
    let mid = from + (to - from) / 2;
    let frame = client.frame(mid);
    let card = (frame.resolved.iter())
        .find(|element| element.role == Role::Card && element.id.0 == u32::from(slot.0))
        .expect("the held card is drawn");
    let position = (card.corners[0] + card.corners[2]) / 2.0;
    client.handle(Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Move,
        position,
        button: Button::Primary,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
    let mut shown = 0;
    for step in 1..=8 {
        let frame = client.frame(mid + step * MS);
        let drawn =
            |words: &str| (frame.resolved.iter()).any(|element| frame.name(element.name) == words);
        if !drawn("Transforms Into") {
            continue;
        }
        shown += 1;
        assert!(!drawn("Opponent's Turn"), "frame {step} draws both");
    }
    assert!(shown > 0, "hovering the card shows its back face");
}

/// A choice prompt such as "Discard a card." draws its question near the middle of the window,
/// just above the lower half. A back face pushed up above the phase stops must also clear that
/// question, or move to the other side of the card.
#[test]
fn the_back_face_of_a_hand_card_clears_a_prompt_question() {
    for held in 1..=8 {
        let mut view = table();
        for _ in 2..held {
            view.card(ZoneName::Hand, Side::YOU, "Tithing Blade");
        }
        let mut update = view.update();
        let mut held_slots = Vec::new();
        for object in &mut update.view.objects {
            if object.zone == ZoneName::Hand && object.owner == Side::YOU {
                if held_slots.len() >= held {
                    object.zone = ZoneName::Library;
                    continue;
                }
                object.name = Some("Tithing Blade".to_owned());
                object.other_face = Some("Consuming Sepulcher".to_owned());
                held_slots.push(object.slot);
            }
        }
        ask_for_hand_pick(
            &mut update,
            &held_slots,
            Purpose::Discard,
            "Choose a card from your hand to discard.",
            testing::one_pick(),
        );
        let size = Size {
            width: 1440.0,
            height: 900.0,
        };
        let mut messages = vec![FixtureMessage::game_update(&update)];
        messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
        let mut page = Page::new(
            crate::test_data::data(),
            Recording(messages).into(),
            Side::YOU,
            size,
        )
        .expect("the view can be read");
        page.still();
        page.find("text \"Choose a card from your hand to discard.\"");
        for slot in held_slots {
            hover(&mut page, &format!("card #{}", slot.0));
            page.still();
            page.find(BACK);
            let context = context(size);
            let mut faults = reachable(page.frame(), &context);
            faults.extend(text_overlap(page.frame(), &context));
            assert!(
                faults.is_empty(),
                "{held} held, card #{}: {faults:?}",
                slot.0
            );
        }
    }
}

/// Moving from a stack spell to a transforming hand card can position the question again
/// in the same frame that first shows the back face. Step the client directly to check that
/// frame, since the story driver settles the scene before measuring it.
#[test]
fn the_first_back_face_frame_clears_the_moved_prompt_question() {
    let mut view = table();
    view.card(ZoneName::Hand, Side::YOU, "Island");
    let card = view.card(ZoneName::Hand, Side::YOU, "Tamiyo, Inquisitive Student");
    card.other_face = Some("Tamiyo, Seasoned Scholar".to_owned());
    let tamiyo = card.slot;
    for _ in 0..3 {
        view.card(ZoneName::Hand, Side::YOU, "Island");
    }
    view.card(ZoneName::Stack, Side::OPPONENT, "Flame of Anor");
    view.card(ZoneName::Stack, Side::YOU, "Force of Negation");
    let mut update = view.update();
    ask_for_hand_pick(
        &mut update,
        &[tamiyo],
        Purpose::ExileCost,
        "Exile a creature card.",
        testing::one_pick(),
    );
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the exile prompt opens")
    .with_font_scale(app_client::settings::FontScale::Percent150);
    hover(&mut page, "card \"Force of Negation\"");
    page.still();
    page.find("region \"Force of Negation, inspected\"");
    let index = page.find(&format!("card #{}", tamiyo.0)).index;
    let position = kit_scene::hit::uncovered(page.frame(), index)
        .unwrap()
        .centre();
    let client = page.client_mut();
    let at = 60_000 * MS;
    client.frame(at);
    client.handle(Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Move,
        position,
        button: Button::None,
        wheel: Vec2::ZERO,
        modifiers: Modifiers::default(),
    })));
    let mut preview_shown = false;
    for step in 1..=5 {
        let frame = client.frame(at + step * 16 * MS);
        let drawn = |name| {
            frame
                .resolved
                .iter()
                .any(|element| element.role == Role::Text && frame.name(element.name) == name)
        };
        assert!(drawn("Exile a creature card."));
        if drawn("Transforms Into") {
            preview_shown = true;
            let faults = text_overlap(frame, &context(size));
            assert!(faults.is_empty(), "frame {step}: {faults:?}");
        }
    }
    assert!(preview_shown, "hovering Tamiyo shows her back face");
}

fn ask_for_hand_pick(
    update: &mut GameUpdate,
    held_slots: &[ObjectId],
    purpose: Purpose,
    question: &str,
    body: ShapeBody,
) {
    let mut prompt = testing::prompt(
        purpose,
        question,
        vec![PromptButton {
            id: ButtonId::Confirm,
            label: Msg::literal("Submit 0"),
            caption: Msg::literal(""),
            enabled: false,
            primary: true,
            kind: ButtonKind::Other,
        }],
        body,
    );
    prompt.marks = held_slots
        .iter()
        .map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .collect();
    update.view.status = Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: vellum_protocol::SessionId(1),
                seq: 1,
            },
            kind: Kind::Target,
            candidates: held_slots
                .iter()
                .map(|&slot| CandidateView {
                    label: Msg::literal(
                        update
                            .view
                            .objects
                            .iter()
                            .find(|object| object.slot == slot)
                            .and_then(|object| object.name.as_deref())
                            .expect("a card in the player's hand"),
                    ),
                    option: Candidate::Object { slot },
                    payments: Vec::new(),
                    blocks: Vec::new(),
                    nth: None,
                    text: None,
                    targets: Vec::new(),
                })
                .collect(),
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(prompt),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: false,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    };
}

#[test]
fn the_back_face_during_a_quick_drag_clears_the_discard_question() {
    let faults = quick_drag_faults(5, Vec2::new(480.0, 600.0));
    assert!(faults.is_empty(), "{faults:?}");
}

#[test]
fn the_back_face_during_a_quick_drag_leaves_phase_stops_reachable() {
    let faults = quick_drag_faults(8, Vec2::new(720.0, 630.0));
    assert!(faults.is_empty(), "{faults:?}");
}

/// A drag can start and end between two draws. The normal story driver draws along the drag
/// path, so this fixture delivers the whole gesture before drawing its first frame.
fn quick_drag_faults(transforming_index: usize, drop: Vec2) -> Vec<kit_probe::agent::Fault> {
    let mut view = table();
    for index in 2..10 {
        let name = if index == transforming_index {
            "Tamiyo, Inquisitive Student"
        } else {
            "Island"
        };
        let card = view.card(ZoneName::Hand, Side::YOU, name);
        if index == transforming_index {
            card.other_face = Some("Tamiyo, Seasoned Scholar".to_owned());
        }
    }
    let mut update = view.update();
    let hand: Vec<_> = update
        .view
        .objects
        .iter()
        .filter(|object| object.zone == ZoneName::Hand && object.owner == Side::YOU)
        .map(|object| object.slot)
        .collect();
    ask_for_hand_pick(
        &mut update,
        &hand,
        Purpose::Cleanup,
        "Discard 3 cards.",
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 3,
            most: 3,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: None,
        },
    );
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the discard fixture opens")
    .with_font_scale(app_client::settings::FontScale::Percent150);
    page.still();
    hover(&mut page, "card \"Tamiyo, Inquisitive Student\"");
    page.still();
    let start = page
        .find("card \"Tamiyo, Inquisitive Student\"")
        .rect
        .centre();
    let client = page.client_mut();
    let at = 60_000 * MS;
    client.frame(at);
    for (phase, position) in [
        (PointerPhase::Down, start),
        (PointerPhase::Move, start.lerp(drop, 0.5)),
        (PointerPhase::Move, drop),
        (PointerPhase::Up, drop),
    ] {
        client.handle(Input::Device(DeviceInput::Pointer(Pointer {
            id: 0,
            kind: PointerKind::Mouse,
            phase,
            position,
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        })));
    }
    let frame = client.frame(at + 16 * MS);
    assert!(
        frame.resolved.iter().any(|item| {
            item.role == Role::Card
                && frame.name(item.name) == "Tamiyo, Inquisitive Student"
                && item.state.has(StateBits::MOVING)
        }),
        "the card is still returning to the hand"
    );
    for expected in ["Transforms Into", "Discard 3 cards."] {
        assert!(
            frame
                .resolved
                .iter()
                .any(|item| { item.role == Role::Text && frame.name(item.name) == expected }),
            "{expected} should be visible on the release frame"
        );
    }
    let context = context(size);
    let mut faults = reachable(frame, &context);
    faults.extend(text_overlap(frame, &context));
    faults
}

/// The inspector follows the card the last frame found under the pointer, so the first frame of
/// a mode chooser ("Choose one") still reads the hand card the pointer was on, as after an
/// Undo. The chooser's shade lies over the hand by then, and the back face would stand on the
/// controls around the chooser.
#[test]
fn the_back_face_of_a_hand_card_leaves_with_a_chooser_that_covers_the_hand() {
    let sources = stories::embedded();
    let source = (sources.iter())
        .find(|source| source.name == "story/game_table/choice-modes")
        .expect("the mode chooser story");
    let parsed = Story::parse(&source.text).expect("embedded story parses");
    let Body::Capture { capture, .. } = parsed.body else {
        panic!("the story is a capture");
    };
    let mut before = capture.messages;
    let mut chooser = None;
    let mut held = Vec::new();
    for message in &mut before {
        let FixtureMessage::Event { payload, .. } = message else {
            continue;
        };
        let objects = payload.pointer_mut("/view/objects");
        for object in objects
            .and_then(|objects| objects.as_array_mut())
            .into_iter()
            .flatten()
        {
            if object["zone"] == "hand" && object["owner"] == "you" {
                object["name"] = "Tithing Blade".into();
                object["otherFace"] = "Consuming Sepulcher".into();
                held.push(object["slot"].as_u64().expect("a slot"));
            }
        }
        if payload.pointer("/view/status/decision").is_some() {
            chooser = Some(payload.clone());
            payload["view"]["status"] =
                serde_json::to_value(table().update().view.status).expect("a status");
        }
    }
    let chooser: GameUpdate =
        serde_json::from_value(chooser.expect("the chooser's view")).expect("a game update");
    assert!(!held.is_empty(), "a hand");
    let size = Size {
        width: 1180.0,
        height: 820.0,
    };
    for slot in held {
        let mut page = Page::new(
            crate::test_data::data(),
            Recording(before.clone()).into(),
            capture.seat,
            size,
        )
        .expect("the view can be read");
        page.client_mut()
            .handle(Input::MoreCards(Box::new(card_records_among(
                ["Tithing Blade", "Consuming Sepulcher"],
                TokenMakers::NONE,
            ))));
        page.still();
        hover(&mut page, &format!("card #{slot}"));
        page.find("text \"Transforms Into\"");
        let client = page.client_mut();
        client.handle(Input::Update(Box::new(chooser.clone())));
        // Later than anything the page has drawn.
        let frame = client.frame(60_000 * MS);
        let drawn =
            |words: &str| (frame.resolved.iter()).any(|element| frame.name(element.name) == words);
        assert!(drawn("Target player draws two cards."), "the chooser");
        assert!(!drawn("Transforms Into"), "card #{slot}");
        let faults = reachable(frame, &context(size));
        assert!(faults.is_empty(), "card #{slot}: {faults:?}");
    }
}

#[test]
fn the_back_face_of_a_card_in_a_choosers_row_cuts_no_heading() {
    let mut view = table();
    let held: Vec<ObjectId> = (0..12)
        .map(|_| {
            let card = view.card(ZoneName::Hand, Side::YOU, "Tamiyo, Inquisitive Student");
            card.other_face = Some("Tamiyo, Seasoned Scholar".to_owned());
            card.slot
        })
        .collect();
    let mut update = view.update();
    let pile = |label: &'static str, place, cards, exactly| Pile {
        label: Msg::literal(label),
        place: Some(place),
        cards,
        exactly,
        closed: false,
        face_down: false,
    };
    let body = ShapeBody::Split {
        piles: vec![
            pile("Top", PlaceName::Top, Vec::new(), Some(2)),
            pile("Hand", PlaceName::Hand, held.clone(), None),
        ],
    };
    ask_for_hand_pick(
        &mut update,
        &held,
        Purpose::Arrange,
        "Put two cards on top.",
        body,
    );
    let mut messages = vec![FixtureMessage::game_update(&update)];
    messages.insert(0, fixture_message(&messages, TokenMakers::NONE));
    let size = Size {
        width: 1440.0,
        height: 900.0,
    };
    let mut page = Page::new(
        crate::test_data::data(),
        Recording(messages).into(),
        Side::YOU,
        size,
    )
    .expect("the chooser opens");
    page.still();
    let mut faults = Vec::new();
    for slot in &held {
        let card = format!("card #{}", slot.0);
        // Closes the last card's panel, which covers its neighbors.
        hover(&mut page, "button \"Submit 0\"");
        page.still();
        hover(&mut page, &card);
        page.still();
        let panel = page.find("region \"Transforms Into: Tamiyo, Seasoned Scholar\"");
        let panel = kit_scene::hit::bounds(&page.frame().resolved[panel.index as usize]);
        // A top edge inside the heading's strip cuts the word as soon as the card moves.
        let heading = page.find("text \"Hand\"");
        let heading = kit_scene::hit::bounds(&page.frame().resolved[heading.index as usize]);
        assert!(
            panel.right() <= heading.x
                || panel.x >= heading.right()
                || panel.y <= heading.y
                || panel.y >= heading.bottom(),
            "panel {panel:?} cuts heading {heading:?}"
        );
        faults.extend(text_overlap(page.frame(), &context(size)));
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
