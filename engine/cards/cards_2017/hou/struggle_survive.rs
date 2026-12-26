// Generated from the card store by `just card header`: notes go below the end marker.
//! Struggle {2}{R}
//! Instant
//!
//! Struggle deals damage to target creature equal to the number of lands you control.
//!
//! Survive {1}{G}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Each player shuffles their graveyard into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StruggleSurvive,
    PrintedShape::Struggle,
    &[
        Printed::Struggle.abilities(&[Ability::spell()
            .recipient_first()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            })]),
        Printed::Survive
            .abilities(&[Ability::spell().effect(&shuffle_into(
                each_player(),
                graveyard_of(&Players::EachPlayer),
            ))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
