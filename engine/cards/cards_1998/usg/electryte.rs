// Generated from the card store by `just card header`: notes go below the end marker.
//! Electryte {3}{R}{R}
//! Creature — Trilobite Beast, 3/3
//!
//! Whenever this creature deals combat damage to defending player, it deals damage equal to its
//! power to each blocking creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electryte
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Damage(
            DamageInstruction::DealDamageFrom {
                from: this(),
                to: &Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::Blocking,
                ]))),
                amount: Amount::Power(this()),
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
