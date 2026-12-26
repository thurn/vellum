//! The count beside a card with an undergrowth ability: the creature cards in its controller's
//! graveyard. MTG Arena shows it on the card in hand and on the spell on the stack, so a player
//! need not open the graveyard before casting (`kvVLJ_cS_KE` 1:49.0 and 1:50.3).
//!
//! Undergrowth is an ability word, which [CR 207.2c] says has "no special rules meaning".
//!
//! [CR 207.2c]: https://yawgatog.com/resources/magic-rules/#R2072c

use vellum_engine::card::{Designation, Types};
use vellum_engine::{GameTable, Layout, Observation, Zone};

/// The count of the card in `slot` ([`super::ObjectView::undergrowth`]). A graveyard is public,
/// so both players see the count of a spell, while a card in hand shows its only to its owner.
pub(super) fn of<L: Layout>(t: &GameTable, obs: Observation<'_, L>, slot: L::Slot) -> Option<u32> {
    let object = obs.object(slot);
    let player = match object.zone() {
        Zone::Hand if object.owner() == Some(obs.viewer()) => obs.viewer(),
        Zone::Stack if obs.knows(slot) && !object.face().is_face_down() => obs.controller(slot),
        _ => return None,
    };
    let counts = (obs.shown().copiable(slot).face(t).abilities.iter())
        .any(|ability| ability.designation() == Designation::Undergrowth);
    if !counts {
        return None;
    }
    let creatures = (obs.graveyard(player).iter())
        .filter(|&&card| obs.shown().card_behind(card).is_some())
        .filter(|&&card| obs.shown().types(t, card).contains(Types::CREATURE))
        .count();
    Some(u32::try_from(creatures).unwrap_or(u32::MAX))
}
