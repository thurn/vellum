// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Descent
//! Land
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {4}, {T}, Tap an untapped legendary creature you control: Venture into the dungeon. Activate
//! only as a sorcery. (Enter the first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 1bdba223c194, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::DungeonDescent
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}"),
            &[
                CostPart::TAP,
                CostPart::Chosen(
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
                ),
            ],
        ))
        .as_a_sorcery()
        .effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
