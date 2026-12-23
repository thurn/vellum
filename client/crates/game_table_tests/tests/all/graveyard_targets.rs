//! A graveyard's pile draws only its top cards, so a card in it that a spell or ability on the
//! stack targets lies on top while the stack names it. Otherwise the arrow to it ends on another
//! card's face, and the player who did not choose the target cannot tell which card it is.
//!
//! No generic interface check covers this: when one spell targets two cards of a graveyard, one
//! of them does lie under the other, so a covered target is not always a fault.

use game_table::profiles::Profile;
use game_table::table::{Camera, Scroll, Window, place};
use kit_ui::input::{Insets, Size};
use vellum_protocol::protocol::{ObjectId, PlayerView, Side, StackItem, TargetRef, ZoneName};
use vellum_protocol::testing::ViewBuilder;

use crate::reference;

/// The cards of `slots` in `view`'s placement, from the top of their pile down.
fn from_the_top(view: &PlayerView, slots: &[ObjectId]) -> Vec<ObjectId> {
    let window = Window {
        keyboard: 0.0,
        size_class: None,
        size: Size {
            width: 1440.0,
            height: 900.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    };
    let data = crate::test_data::data();
    let profile = Profile::for_window(&data.profiles, window);
    let camera = Camera::fit(profile.data().table.camera, window);
    let placement = place(
        view,
        &[],
        &reference(),
        &camera,
        &Scroll::default(),
        &data.verbs.lift,
    );
    let rest = |slot| placement.get(slot).expect("every card has a place");
    let mut slots = slots.to_vec();
    slots.sort_by(|&a, &b| {
        let height = |slot| rest(slot).pose.position.z;
        height(b).total_cmp(&height(a))
    });
    assert!(rest(slots[0]).visible, "the top card is drawn");
    slots
}

/// Makes the item at `index` of the stack target the object in `slot`.
fn aim(view: &mut PlayerView, index: usize, slot: ObjectId) {
    let (StackItem::Spell { targets, .. } | StackItem::Ability { targets, .. }) =
        &mut view.stack[index];
    *targets = vec![TargetRef::Object { slot }];
}

#[test]
fn a_targeted_graveyard_card_lies_on_top_of_its_pile() {
    for side in [Side::YOU, Side::OPPONENT] {
        let mut builder = ViewBuilder::new();
        let [a, b, c, d] = ["Serra Angel", "Grizzly Bears", "Island", "Brainstorm"]
            .map(|name| builder.card(ZoneName::Graveyard, side, name).slot);
        for _ in 0..2 {
            builder.card(ZoneName::Stack, side, "Reanimate");
        }
        let mut view = builder.build();
        let all = [a, b, c, d];
        assert_eq!(from_the_top(&view, &all), [d, c, b, a], "no target");
        aim(&mut view, 0, a);
        assert_eq!(from_the_top(&view, &all), [a, d, c, b], "one target");
        aim(&mut view, 1, b);
        assert_eq!(
            from_the_top(&view, &all),
            [b, a, d, c],
            "the target of the top item, whose arrow is drawn, lies highest"
        );
        view.stack.clear();
        assert_eq!(from_the_top(&view, &all), [d, c, b, a], "targets gone");
    }
}
