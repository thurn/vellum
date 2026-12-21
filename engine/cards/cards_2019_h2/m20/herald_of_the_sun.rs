// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of the Sun {4}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! {3}{W}: Put a +1/+1 counter on another target creature with flying.
// End of the generated card header.
// Phase draft fbcf6dfcf078: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
