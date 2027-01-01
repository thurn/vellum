// Generated from the card store by `just card header`: notes go below the end marker.
//! Price of Progress {1}{R}
//! Instant
//!
//! Price of Progress deals damage to each player equal to twice the number of nonbasic lands that
//! player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PriceOfProgress
    .abilities(&[Ability::spell().recipient_first().effect(&Effect::Damage(
        DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Times(
                    2,
                    &Amount::Count(&permanents_controlled_by(
                        &Players::ThatPlayer,
                        Filter::All(&[
                            Filter::Types(Types::LAND),
                            Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                        ]),
                    )),
                ),
            )],
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
