// Generated from the card store by `just card header`: notes go below the end marker.
//! Rumbling Rockslide {3}{R}
//! Sorcery
//!
//! Rumbling Rockslide deals damage to target creature equal to the number of lands you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RumblingRockslide
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card();
