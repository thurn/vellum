//! What both players see of a permanent that was cast as though it had flash.

use vellum_cards::names::{ARMOR_OF_THORNS, FOREST, GRIZZLY_BEARS, LIGHTNING_BOLT, MOUNTAIN};
use vellum_engine::TurnStep;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::prelude::{Action, ME, P0, P1, Resolve, Scenario, THEM};
use vellum_session::protocol::{DesignationView, ZoneName};

use crate::common::views;

/// Whether each view of the permanent, in order and for one seat, says that it is sacrificed.
fn marked(board: &Scenario, seat: usize) -> Vec<bool> {
    views(board, |_, _, _| {})
        .iter()
        .filter_map(|pair| {
            (pair[seat].objects.iter())
                .find(|o| {
                    o.name.as_deref() == Some(ARMOR_OF_THORNS) && o.zone == ZoneName::Battlefield
                })
                .map(|o| {
                    o.designations
                        .contains(&DesignationView::SacrificedAtCleanup)
                })
        })
        .collect()
}

#[test]
fn both_seats_are_told_of_the_sacrifice_only_after_an_instant_speed_cast() {
    const FLASH: Action = Action::Cast {
        player: P0,
        card: ARMOR_OF_THORNS,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    const IN_THEIR_TURN: Scenario = Scenario::new("Cast in the other player's turn")
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[ARMOR_OF_THORNS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[THEM.passes(), FLASH, Resolve]);
    const AS_A_SORCERY: Scenario = Scenario::new("Cast as a sorcery could be")
        .battlefield(P0, &[GRIZZLY_BEARS, FOREST, FOREST])
        .hand(P0, &[ARMOR_OF_THORNS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .actions(&[ME.casts(ARMOR_OF_THORNS), Resolve]);
    for seat in [0, 1] {
        let flashed = marked(&IN_THEIR_TURN, seat);
        // The mark goes as the delayed ability triggers, while the permanent is still there.
        assert_eq!(flashed.first(), Some(&true));
        let sorcery = marked(&AS_A_SORCERY, seat);
        assert!(!sorcery.is_empty() && !sorcery.iter().any(|&m| m));
    }
}
