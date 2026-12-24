// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Sun {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! {3}{W}: Put a +1/+1 counter on another target creature with flying.
// End of the generated card header.
// Provisional (unread fbcf6dfcf078, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfTheSun
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{W}")))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            )
            .other(),
        )
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
