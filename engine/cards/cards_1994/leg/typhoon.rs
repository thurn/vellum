// Generated from the card store by `just card header`: notes go below the end marker.
//! Typhoon {2}{G}
//! Sorcery
//!
//! Typhoon deals damage to each opponent equal to the number of Islands that player controls.
// End of the generated card header.
// Provisional (unread d91774035f1d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Typhoon
    .abilities(&[Ability::spell().recipient_first().effect(&Effect::Damage(
        DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_opponent()),
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Subtype(Subtype::Island),
                )),
            )],
        },
    ))])
    .card();
