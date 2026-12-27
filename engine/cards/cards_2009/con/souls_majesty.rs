// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul's Majesty {4}{G}
//! Sorcery
//!
//! Draw cards equal to the power of target creature you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulsMajesty
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&Effect::Draw {
            player: Players::You,
            count: Amount::Power(target()),
        })])
    .card();
