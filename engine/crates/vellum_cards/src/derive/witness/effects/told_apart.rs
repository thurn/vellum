//! The openings played after every other one of a card, for the numbers, players, targets and
//! filters that the earlier ones leave in doubt. A new opening goes at the end of its card's
//! list, so that no earlier scenario's number changes.

use vellum_card::CardDef;

use super::{counted, dealt, searched};
use crate::derive::recipe::Opening;

pub(in crate::derive) fn told_apart_openings(def: &'static CardDef) -> Vec<Opening> {
    let mut out = Vec::new();
    for (i, ability) in def.front().abilities.iter().enumerate() {
        searched::openings(def, i, ability, &mut out);
        counted::openings(def, i, ability, &mut out);
        dealt::openings(def, i, ability, &mut out);
    }
    counted::card_openings(def, &mut out);
    out
}
