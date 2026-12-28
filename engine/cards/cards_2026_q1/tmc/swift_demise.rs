// Generated from the card store by `just card header`: notes go below the end marker.
//! Swift Demise {2}{B}
//! Instant
//!
//! Swift Demise deals 1 damage to target creature. Then destroy each creature you don't control
//! that was dealt damage this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwiftDemise
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Whose(&Players::You)),
                Filter::DealtDamageThisTurn,
            ]))),
        ]))])
    .wordings(&[Wording::of(0).says_each().joined(&[Join::StopThen])])
    .card();
