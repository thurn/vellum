// Generated from the card store by `just card header`: notes go below the end marker.
//! Leeches {1}{W}{W}
//! Sorcery
//!
//! Target player loses all poison counters. Leeches deals that much damage to that player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Leeches
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::Counters(CounterEffect::RemovePlayerCounters {
                player: target_player(),
                kind: Some(CounterKind::Poison),
                count: Amount::PlayerCounters(target_player(), CounterKind::Poison),
                up_to: false,
            }),
            Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::ThatMany,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
