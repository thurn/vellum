//! A pick of a Role behind a creature on a phone, where the creature and what is attached to it
//! are one touch target: the press opens the viewer rather than pick either, the Role is picked
//! there, and the creature wears the mark of what is selected behind it.

use glam::Vec2;
use kit_frame::frame::{Frame, Role};
use kit_scene::hit::bounds;
use vellum_protocol::GameUpdate;
use vellum_protocol::prompt::{Click, Marked};
use vellum_protocol::protocol::{CardType, DecisionView, Kind, ObjectId, Side, Status, ZoneName};
use vellum_protocol::script::{Mark, Subject};
use vellum_protocol::testing::ViewBuilder;

use super::collapsed_row::{clicks, client, tap};
use super::flat_layer::{decision, prompt};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;

/// A creature token with a Role behind it, both of which can be sacrificed, and `role` the mark
/// on the Role.
fn sacrificing(role: Mark) -> (GameUpdate, [ObjectId; 2]) {
    let mut builder = ViewBuilder::new();
    let token = builder.card(ZoneName::Battlefield, Side::YOU, "Knight Token");
    token.types = vec![CardType::Creature];
    let host = token.slot;
    let behind = builder.card(ZoneName::Battlefield, Side::YOU, "Monster");
    behind.types = vec![CardType::Enchantment];
    behind.attached_to = Some(host);
    let behind = behind.slot;
    let mut update = builder.update();
    let mut prompt = prompt("Sacrifice an artifact, enchantment, or token.");
    prompt.marks = [(host, Mark::Eligible), (behind, role)]
        .map(|(slot, mark)| Marked {
            on: Subject::Object { slot },
            mark,
        })
        .to_vec();
    update.view.status = Status::Deciding {
        decision: DecisionView {
            id: decision(),
            kind: Kind::ChooseObject,
            candidates: Vec::new(),
            resolving: None,
            prompt: Box::new(prompt),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: true,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    };
    (update, [host, behind])
}

/// The middle of the card in `slot` as it is drawn.
fn middle(frame: &Frame, slot: ObjectId) -> Vec2 {
    let card = (frame.resolved.iter())
        .find(|element| element.role == Role::Card && element.id.0 == u32::from(slot.0))
        .expect("the card is drawn");
    bounds(card).centre()
}

/// The marks drawn, by name.
fn marks(frame: &Frame) -> Vec<&str> {
    (frame.resolved.iter())
        .filter(|element| element.role == Role::Mark)
        .map(|element| frame.name(element.name))
        .collect()
}

#[test]
fn a_press_on_a_creature_with_a_role_opens_the_viewer_where_either_is_picked() {
    let (update, [host, role]) = sacrificing(Mark::Eligible);
    let mut client = client(update);
    let frame = client.frame(500 * MS).clone();
    tap(&mut client, middle(&frame, host));
    client.frame(516 * MS);
    let frame = client.frame(1_500 * MS).clone();
    assert_eq!(clicks(&mut client), Vec::new(), "the press picks neither");

    for slot in [role, host] {
        tap(&mut client, middle(&frame, slot));
        client.frame(1_516 * MS);
        let on = Subject::Object { slot };
        assert_eq!(clicks(&mut client), vec![Click::On { on }]);
    }
}

#[test]
fn a_creature_wears_only_the_selected_mark_of_the_role_behind_it() {
    for (role, worn) in [(Mark::Eligible, "eligible"), (Mark::Selected, "selected")] {
        let (update, _) = sacrificing(role);
        let mut client = client(update);
        // The marks begin to come up in the frame that shows the prompt.
        client.frame(500 * MS);
        assert_eq!(marks(client.frame(1_500 * MS)), [worn]);
    }
}
