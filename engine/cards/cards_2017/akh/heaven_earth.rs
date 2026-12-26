// Generated from the card store by `just card header`: notes go below the end marker.
//! Heaven {X}{G}
//! Instant
//!
//! Heaven deals X damage to each creature with flying.
//!
//! Earth {X}{R}{R}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Earth deals X damage to each creature without flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HeavenEarth,
    PrintedShape::Heaven,
    &[
        Printed::Heaven.abilities(&[Ability::spell().effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
            ]))),
            amount: Amount::X,
        })]),
        Printed::Earth
            .abilities(&[Ability::spell().effect(&Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    creature(),
                    Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                ]))),
                amount: Amount::X,
            })])
            .casting(&[CastingOption::Aftermath]),
    ],
);
