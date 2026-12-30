// Generated from the card store by `just card header`: notes go below the end marker.
//! Plague Drone {3}{B}
//! Creature — Demon, 3/3
//!
//! Flying
//! Rot Fly — If an opponent would gain life, that player loses that much life instead.
// End of the generated card header.
// Provisional (unread 7f07bee15c47, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlagueDrone
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::lose_instead_of_gain(
        Players::EachOpponent,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Rot Fly")])
    .card();
