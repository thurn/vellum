//! Picking cards that share a press area. A creature and its Role open a viewer on a phone.
//! Interchangeable permanents share one target on both layouts.

use app_client::Input;
use glam::Vec2;
use kit_frame::frame::{Frame, Role};
use kit_scene::hit::bounds;
use kit_ui::input::{Insets, PointerPhase, Size};
use vellum_protocol::GameUpdate;
use vellum_protocol::prompt::{Click, Marked, Purpose, ShapeBody};
use vellum_protocol::protocol::{
    Candidate, CardType, DecisionView, Kind, ObjectId, Side, Status, ZoneName,
};
use vellum_protocol::script::{Arrow, Mark, Subject};
use vellum_protocol::testing::{self, ViewBuilder};

use super::collapsed_row::{clicks, client, tap};
use super::flat_layer::{decision, pointer, prompt};
use super::prompts::deciding;
use super::stack_targets::target;
use super::touch::client_in;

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
            resolving_above: 0,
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

/// Both copies carry the eligible mark when Teferi's emblem asks for a target.
/// Reachability checks can see a pressable card, but only the outgoing click
/// tells us whether the session gets the one slot it offers for the pair (K20).
#[test]
fn pressing_a_pile_targets_the_copy_the_session_offers() {
    let mut board = ViewBuilder::new();
    let slots = [(); 2].map(|()| {
        let card = board.card(ZoneName::Battlefield, Side::OPPONENT, "Portable Hole");
        card.types = vec![CardType::Artifact];
        card.slot
    });
    let mut pick = testing::prompt(
        Purpose::Target,
        "Target a permanent an opponent controls.",
        Vec::new(),
        ShapeBody::Pick {
            tray: Vec::new(),
            least: 1,
            most: 1,
            picked: Vec::new(),
            warned: Vec::new(),
            blocked: Vec::new(),
            aim: Some(Arrow::HostileTarget),
        },
    );
    pick.marks = slots
        .map(|slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .to_vec();
    let slot = slots[0];
    let offered = target("Portable Hole", Candidate::Object { slot });
    let Input::Update(mut update) = deciding(&board, pick, vec![offered]) else {
        unreachable!("deciding supplies an update")
    };
    let Status::Deciding { decision } = &mut update.view.status else {
        unreachable!("deciding supplies a decision")
    };
    decision.kind = Kind::Target;
    update.view.battlefield.reverse();

    for (width, height, touch) in [(1600.0, 900.0, false), (393.0, 759.0, true)] {
        let size = Size { width, height };
        let mut client = client_in(*update.clone(), size, Insets::default());
        let frame = client.frame(500 * MS);
        let pile = frame
            .resolved
            .iter()
            .find(|card| card.role == Role::Card && card.count == 2)
            .expect("the two copies share a pile");
        let at = bounds(pile).centre();
        if touch {
            tap(&mut client, at);
        } else {
            client.handle(pointer(PointerPhase::Down, at));
            client.handle(pointer(PointerPhase::Up, at));
        }
        client.frame(516 * MS);
        let on = Subject::Object { slot };
        assert_eq!(clicks(&mut client), [Click::On { on }], "{size:?}");
    }
}

/// A pile can display an eligible mark for both cards while every tap sends the top slot.
/// The frame checks cannot see which answer the client sends to the session.
#[test]
fn tapping_either_identical_token_sends_its_own_attachment_choice() {
    let mut board = ViewBuilder::new();
    let slots = [(); 2].map(|()| {
        let token = board.card(ZoneName::Battlefield, Side::YOU, "Rebel Token");
        token.types = vec![CardType::Creature];
        token.token = true;
        token.slot
    });
    let mut pick = testing::prompt(
        Purpose::Attach,
        "Choose a creature.",
        Vec::new(),
        testing::one_pick(),
    );
    pick.marks = slots
        .map(|slot| Marked {
            on: Subject::Object { slot },
            mark: Mark::Eligible,
        })
        .to_vec();
    let choices = slots.map(|slot| target("Rebel Token", Candidate::Object { slot }));
    let Input::Update(mut update) = deciding(&board, pick, choices.into()) else {
        unreachable!("deciding supplies an update")
    };
    let Status::Deciding { decision } = &mut update.view.status else {
        unreachable!("deciding supplies a decision")
    };
    decision.kind = Kind::ChooseObject;
    let viewport = Size {
        width: 393.0,
        height: 759.0,
    };
    for slot in slots {
        let mut client = client_in(*update.clone(), viewport, Insets::default());
        let at = middle(client.frame(500 * MS), slot);
        tap(&mut client, at);
        client.frame(516 * MS);
        let on = Subject::Object { slot };
        assert_eq!(clicks(&mut client), [Click::On { on }]);
    }
}
