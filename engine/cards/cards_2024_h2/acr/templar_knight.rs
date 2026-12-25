// Generated from the card store by `just card header`: notes go below the end marker.
//! Templar Knight {1}{W}
//! Creature — Human Knight, 3/1
//!
//! Vigilance
//! {W}, Tap five untapped attacking creatures you control named Templar Knight: Search your library
//! for a legendary artifact card, put it onto the battlefield, then shuffle.
//! A deck can have any number of cards named Templar Knight.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemplarKnight
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{W}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        yours(),
                        Filter::Attacking,
                        Filter::Named(Card::TemplarKnight),
                    ]),
                    other: false,
                    measure: Measure::Count(5),
                },
            )],
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Supertypes(Supertypes::LEGENDARY),
                Filter::Types(Types::ARTIFACT),
            ]),
            Found::OntoBattlefield,
        )),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
