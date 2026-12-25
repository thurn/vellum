//! The openings played after every other one of a card, for the numbers, players, targets and
//! filters that the earlier ones leave in doubt. A new opening goes at the end of its card's
//! list, so that no earlier scenario's number changes.

use vellum_card::CardDef;
use vellum_scenario::Scenario;

use super::{another_target, counted, dealt, refused, searched, shielded};
use crate::derive::recipe::Opening;

pub(in crate::derive) fn told_apart_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        searched::openings(def, i, ability, &mut out);
        counted::openings(def, i, ability, &mut out);
        dealt::openings(def, i, ability, &mut out);
    }
    counted::card_openings(def, &mut out);
    for (i, ability) in def.front().abilities.iter().enumerate() {
        shielded::openings(def, i, ability, &mut out);
    }
    out.extend(shielded::destroy_with_the_wearer(def));
    refused::openings(def, &mut out);
    for ability in def.front().abilities {
        out.extend(another_target::opening(def, ability));
    }
    out
}

/// Scenarios that show the card can't be cast, numbered from `next`.
pub(in crate::derive) fn told_apart_unavailable(
    def: &'static CardDef,
    next: usize,
) -> Vec<Scenario> {
    refused::unavailable(def, next)
}
