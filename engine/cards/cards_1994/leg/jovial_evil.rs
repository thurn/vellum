// Generated from the card store by `just card header`: notes go below the end marker.
//! Jovial Evil {2}{B}
//! Sorcery
//!
//! Jovial Evil deals X damage to target opponent, where X is twice the number of white creatures
//! that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JovialEvil
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
                )),
            ),
        })])
    .card();
