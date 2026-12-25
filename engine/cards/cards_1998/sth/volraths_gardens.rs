// Generated from the card store by `just card header`: notes go below the end marker.
//! Volrath's Gardens {1}{G}
//! Enchantment
//!
//! {2}, Tap an untapped creature you control: You gain 2 life. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 62431de84479, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::VolrathsGardens
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        )],
    ))
    .as_a_sorcery()
    .effect(&gain_life(you(), 2))])
    .card();
