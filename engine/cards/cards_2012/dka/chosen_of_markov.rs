// Generated from the card store by `just card header`: notes go below the end marker.
//! Chosen of Markov {2}{B}
//! Creature — Human, 2/2
//!
//! {T}, Tap an untapped Vampire you control: Transform this creature.
//!
//! Markov's Servant
//! Creature — Vampire, 4/4
// End of the generated card header.
// Provisional (unread ab0ea588404e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = card_with_shape(
    Card::ChosenOfMarkov,
    PrintedShape::ChosenOfMarkov,
    &[
        Printed::ChosenOfMarkov.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Vampire),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            ),
        ]))
        .effect(&transform(this()))]),
        Printed::MarkovsServant,
    ],
);
