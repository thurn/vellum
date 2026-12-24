// Generated from the card store by `just card header`: notes go below the end marker.
//! Vermin Gorger {1}{B}
//! Creature — Vampire, 2/2
//!
//! {T}, Sacrifice another creature: Each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (unread 0a0efc9b9077, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VerminGorger
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&sequence(&[
        lose_life(each_opponent(), 2),
        gain_life(you(), 2),
    ]))])
    .card();
