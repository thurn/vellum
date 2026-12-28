// Generated from the card store by `just card header`: notes go below the end marker.
//! Photon Blast Barrage {X}{R}{R}
//! Sorcery
//!
//! When you cast this spell, copy it X times. You may choose new targets for the copies.
//! Photon Blast Barrage deals 1 damage to target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhotonBlastBarrage
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&copy_spell_times(Objects::TriggeredOn, Amount::X)),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
