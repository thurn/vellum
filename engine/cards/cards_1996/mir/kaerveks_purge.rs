// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaervek's Purge {X}{B}{R}
//! Sorcery
//!
//! Destroy target creature with mana value X. If that creature dies this way, Kaervek's Purge deals
//! damage equal to the creature's power to the creature's controller.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KaerveksPurge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Is(those(), Filter::InZone(Zone::Graveyard)),
                &Effect::DealDamage {
                    to: Recipients::Players(its_controller()),
                    amount: Amount::Power(target()),
                },
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
