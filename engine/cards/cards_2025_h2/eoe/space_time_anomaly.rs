// Generated from the card store by `just card header`: notes go below the end marker.
//! Space-Time Anomaly {2}{W}{U}
//! Sorcery
//!
//! Target player mills cards equal to your life total.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpaceTimeAnomaly
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::Life(Players::You),
        })])
    .card();
