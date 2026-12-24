// Generated from the card store by `just card header`: notes go below the end marker.
//! Steppe Glider {4}{W}
//! Creature — Elemental, 2/4
//!
//! Flying, vigilance
//! {1}{W}: Target creature with a +1/+1 counter on it gains flying and vigilance until end of turn.
// End of the generated card header.
// Provisional (unread b620348b4cdc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SteppeGlider
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_counter(CounterKind::PlusOne),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
