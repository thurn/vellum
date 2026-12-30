// Generated from the card store by `just card header`: notes go below the end marker.
//! Mageta the Lion {3}{W}{W}
//! Legendary Creature — Human Spellshaper, 3/3
//!
//! {2}{W}{W}, {T}, Discard two cards: Destroy all creatures except for Mageta. Those creatures
//! can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagetaTheLion
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{W}{W}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ],
    ))
    .effect(&destroy_without_regeneration(Objects::Other(&permanents(
        creature(),
    ))))])
    .card();
