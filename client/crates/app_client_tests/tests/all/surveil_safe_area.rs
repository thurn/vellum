//! A surveil's graveyard lies left of the desktop tray, at a fraction of the table's width
//! (`table::tray_layout`). On a window whose left edge is covered, such as a tablet's camera
//! housing, it must still lie inside the safe area: its rim, its cards and the box a card is let
//! go in, while a card dragged onto it still goes to the graveyard.

use app_client::Input;
use app_client::command::SessionCommand;
use kit_frame::frame::Role;
use kit_scene::hit::{bounds, free_rect};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, PointerKind, Rect, Size};
use vellum_messages::Msg;
use vellum_protocol::prompt::{
    ButtonId, Click, ClickRequest, Marked, Pile, PlaceName, PromptView, Purpose, ShapeBody,
};
use vellum_protocol::protocol::{ObjectId, Side, ZoneName};
use vellum_protocol::script::{Act, Mark, Subject};
use vellum_protocol::testing::{self, ScriptBuilder, ViewBuilder};

use super::flat_layer::client;
use super::prompts::{button, deciding, drag_tray_card, prompt};

const MS: u64 = 1_000_000;

const SIZE: Size = Size {
    width: 1180.0,
    height: 820.0,
};

fn inset(left: f32, right: f32) -> Insets {
    Insets {
        left,
        right,
        ..Insets::default()
    }
}

fn surveil_prompt(builder: &mut ViewBuilder, cards: usize) -> (PromptView, Vec<ObjectId>) {
    let dealt: Vec<_> = (0..cards)
        .map(|_| {
            // A surveilled card is face up to the viewer, so it has a name in the library.
            let card = builder.card(ZoneName::Library, Side::YOU, "Island");
            card.name = Some("Island".to_owned());
            card.slot
        })
        .collect();
    let (graveyard, library) = dealt.split_at(1);
    let pile = |label: &str, place, cards: &[ObjectId]| Pile {
        label: Msg::literal(label.to_owned()),
        place: Some(place),
        cards: cards.to_vec(),
        exactly: None,
        closed: false,
        face_down: false,
    };
    let body = ShapeBody::Split {
        piles: vec![
            pile("Graveyard", PlaceName::Graveyard, graveyard),
            pile("Library", PlaceName::Top, library),
        ],
    };
    let mut surveil = prompt(Purpose::Surveil, "Surveil 2.", Vec::new(), body);
    surveil.marks = dealt
        .iter()
        .map(|&slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .collect();
    (surveil, dealt)
}

#[test]
fn a_surveil_keeps_its_graveyard_inside_the_safe_area() {
    for (insets, cards) in [
        (Insets::default(), 5),
        (Insets::default(), 2),
        (inset(80.0, 0.0), 5),
        (inset(80.0, 0.0), 2),
        (inset(59.0, 59.0), 5),
    ] {
        let mut builder = ViewBuilder::sample();
        builder.script(ScriptBuilder::reset().build());
        let (surveil, dealt) = surveil_prompt(&mut builder, cards);
        let top = dealt[1];
        let mut client = client();
        client.handle(Input::Device(DeviceInput::Surface {
            size: SIZE,
            scale: 2.0,
            safe_area: insets,
        }));
        client.handle(Input::Update(Box::new(builder.update())));
        client.frame(0);
        client.handle(deciding(&builder, surveil, Vec::new()));
        client.frame(MS);
        client.frame(5_000 * MS);
        let safe = client.table().profile().window().safe_rect();
        let side = client.table().profile().data().checks.target_points;
        let case = format!("{cards} cards at {insets:?}");
        let frame = client.frame(10_000 * MS);

        for name in ["Graveyard", "Library"] {
            let rim = (frame.resolved.iter())
                .filter(|element| frame.name(element.name) == name)
                .map(bounds)
                .reduce(|a, b| {
                    if a.width * a.height >= b.width * b.height {
                        a
                    } else {
                        b
                    }
                })
                .unwrap_or_else(|| panic!("no {name} rim with {case}"));
            assert!(
                safe.encloses(rim, Rect::ROUNDING),
                "{name} rim {rim:?} leaves {safe:?} with {case}"
            );
        }
        let card = |slot: ObjectId| {
            (frame.resolved.iter())
                .position(|item| item.role == Role::Card && item.id.0 == u32::from(slot.0))
                .unwrap_or_else(|| panic!("card {slot:?} is drawn with {case}"))
        };
        for &slot in &dealt {
            let at = bounds(&frame.resolved[card(slot)]);
            assert!(
                safe.encloses(at, Rect::ROUNDING),
                "card {at:?} leaves {safe:?} with {case}"
            );
        }
        let source = free_rect(
            frame,
            card(top) as u32,
            Size {
                width: side,
                height: side,
            },
        )
        .unwrap_or_else(|| panic!("the first library card has a press square with {case}"));
        let boxes = client.table().tray_drop_boxes().to_vec();
        assert_eq!(boxes.len(), 2, "{case}");
        for area in &boxes {
            assert!(
                safe.encloses(*area, Rect::ROUNDING),
                "drop box {area:?} leaves {safe:?} with {case}"
            );
        }
        let start = source.centre();
        let grave = boxes[0];
        let end = grave.centre();
        drag_tray_card(&mut client, PointerKind::Mouse, start, end);
        client.frame(10_001 * MS);
        let command = client.next_command();
        assert!(
            matches!(command, Some(SessionCommand::Click(ClickRequest {
                click: Click::Drop { on: Subject::Object { slot }, pile: 0, .. },
                ..
            })) if slot == top),
            "the drop queued {command:?} with {case}"
        );
    }
}

/// Check the frame when playback opens the shade, before the next frame places the tray cards.
#[test]
fn the_first_frame_of_a_tray_shade_blocks_hand_presses() {
    let mut builder = ViewBuilder::sample();
    builder.script(ScriptBuilder::reset().build());
    let hand = builder.card(ZoneName::Hand, Side::YOU, "Plains").slot;
    let mut land = builder
        .card(ZoneName::Battlefield, Side::YOU, "Swamp")
        .clone();
    let (mut surveil, _) = surveil_prompt(&mut builder, 2);
    surveil
        .buttons
        .push(button(ButtonId::Confirm, "Done", true, true));
    let mut client = client();
    client.handle(Input::Update(Box::new(builder.update())));
    client.frame(0);
    land.tapped = true;
    builder.script(testing::script(
        None,
        vec![vec![testing::step(Act::Tap { object: land })]],
        vec![testing::timing(200.0)],
    ));
    client.handle(deciding(&builder, surveil, Vec::new()));
    client.frame(MS);
    let covered = |frame: &kit_frame::frame::Frame| {
        frame.resolved.iter().any(|node| {
            node.role == Role::Button && frame.name(node.name) == "Done" && node.interactive
        })
    };
    let still_playing = client.frame(50 * MS);
    assert!(!covered(still_playing), "the tray waits for playback");
    let opening = client.frame(5_000 * MS);
    assert!(covered(opening), "the tray opens as the script ends");
    let hand = opening
        .resolved
        .iter()
        .find(|node| node.role == Role::Card && node.id.0 == u32::from(hand.0))
        .expect("the hand remains visible under the shade");
    assert!(
        !hand.interactive,
        "the shade blocks the hand as soon as it opens"
    );
}
