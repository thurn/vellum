// Generated from the card store by `just card header`: notes go below the end marker.
//! Syndicate Trafficker {1}{B}
//! Creature — Aetherborn Rogue, 3/1
//!
//! {1}, Sacrifice an artifact: Put a +1/+1 counter on this creature. It gains indestructible until
//! end of turn.
// End of the generated card header.
// Provisional (unread 0d8f021c0813, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SyndicateTrafficker
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
