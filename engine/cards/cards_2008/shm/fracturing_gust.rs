// Generated from the card store by `just card header`: notes go below the end marker.
//! Fracturing Gust {2}{G/W}{G/W}{G/W}
//! Instant
//!
//! Destroy all artifacts and enchantments. You gain 2 life for each permanent destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FracturingGust
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::DestroyedThisWay),
        },
    ]))])
    .card();
