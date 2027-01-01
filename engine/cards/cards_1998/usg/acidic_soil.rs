// Generated from the card store by `just card header`: notes go below the end marker.
//! Acidic Soil {2}{R}
//! Sorcery
//!
//! Acidic Soil deals damage to each player equal to the number of lands they control.
// End of the generated card header.
// Provisional (unread 94f821cf155e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AcidicSoil
    .abilities(&[Ability::spell().recipient_first().effect(&Effect::Damage(
        DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[(
                Recipients::Players(each_player()),
                Amount::Count(&permanents_controlled_by(
                    &Players::ThatPlayer,
                    Filter::Types(Types::LAND),
                )),
            )],
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
