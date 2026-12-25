// Generated from the card store by `just card header`: notes go below the end marker.
//! Scene of the Crime
//! Artifact Land — Clue
//!
//! This land enters tapped.
//! {T}: Add {C}.
//! {T}, Tap an untapped creature you control: Add one mana of any color.
//! {2}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SceneOfTheCrime
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::Chosen(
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
                ),
            ]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
