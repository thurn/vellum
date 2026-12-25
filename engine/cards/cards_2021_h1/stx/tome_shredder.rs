// Generated from the card store by `just card header`: notes go below the end marker.
//! Tome Shredder {2}{R}
//! Creature — Wolf, 2/2
//!
//! Haste
//! {T}, Exile an instant or sorcery card from your graveyard: Put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread a41bb5e2bf81, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TomeShredder
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::exile(
            1,
            Zone::Graveyard,
            Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        ),
    ]))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();
