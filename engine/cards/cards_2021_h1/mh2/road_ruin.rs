// Generated from the card store by `just card header`: notes go below the end marker.
//! Road {2}{G}
//! Instant
//!
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//!
//! Ruin {1}{R}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Ruin deals damage to target creature equal to the number of lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RoadRuin,
    PrintedShape::Road,
    &[
        Printed::Road.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ))]),
        Printed::Ruin
            .abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                })])
            .casting(&[CastingOption::Aftermath]),
    ],
);
