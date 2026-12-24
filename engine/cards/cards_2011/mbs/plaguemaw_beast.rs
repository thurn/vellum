// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaguemaw Beast {3}{G}{G}
//! Creature — Phyrexian Beast, 4/3
//!
//! {T}, Sacrifice a creature: Proliferate. (Choose any number of permanents and/or players, then
//! give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread bb5e34934aa5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlaguemawBeast
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&Effect::Proliferate)])
    .card();
