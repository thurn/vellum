// Generated from the card store by `just card header`: notes go below the end marker.
//! Relic of Legends {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! Tap an untapped legendary creature you control: Add one mana of any color.
// End of the generated card header.
// Provisional (unread f6c64126ca0d, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::RelicOfLegends
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
