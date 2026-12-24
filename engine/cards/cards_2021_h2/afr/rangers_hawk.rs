// Generated from the card store by `just card header`: notes go below the end marker.
//! Ranger's Hawk {W}
//! Creature — Bird, 1/1
//!
//! Flying
//! {3}, {T}, Tap another untapped creature you control: Venture into the dungeon. Activate only as
//! a sorcery. (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 2d4025526a20, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::RangersHawk
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ]),
                    other: true,
                    measure: Measure::Count(1),
                },
            ),
        ],
    ))
    .as_a_sorcery()
    .effect(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
