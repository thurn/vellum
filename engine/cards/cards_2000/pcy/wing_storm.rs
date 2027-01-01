// Generated from the card store by `just card header`: notes go below the end marker.
//! Wing Storm {2}{G}
//! Sorcery
//!
//! Wing Storm deals damage to each player equal to twice the number of creatures that player
//! controls with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingStorm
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
                            Filter::Types(Types::CREATURE),
                            Filter::Keywords(Keywords::FLYING),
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
