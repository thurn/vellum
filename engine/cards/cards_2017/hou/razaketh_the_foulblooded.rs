// Generated from the card store by `just card header`: notes go below the end marker.
//! Razaketh, the Foulblooded {5}{B}{B}{B}
//! Legendary Creature — Demon, 8/8
//!
//! Flying, trample
//! Pay 2 life, Sacrifice another creature: Search your library for a card, put that card into your
//! hand, then shuffle.
// End of the generated card header.
// Provisional (unread 14a9fa57bd23, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazakethTheFoulblooded
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::Life(2),
        CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
    ]))
    .effect(&search(you(), Filter::Any, Found::ToHand))])
    .card();
