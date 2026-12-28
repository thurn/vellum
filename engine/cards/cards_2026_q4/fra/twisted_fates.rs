// Generated from the card store by `just card header`: notes go below the end marker.
//! Twisted Fates {2}{W}{W}{B}
//! Sorcery
//!
//! Destroy target nonland permanent. Put a +1/+1 counter on each creature target player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TwistedFates
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ),
            TargetSpec::player(),
        ])
        .effect(&sequence(&[
            destroy(target()),
            add_counters(
                permanents_controlled_by(&nth_target_player(1), Filter::Types(Types::CREATURE)),
                CounterKind::PlusOne,
                1,
            ),
        ]))])
    .card();
