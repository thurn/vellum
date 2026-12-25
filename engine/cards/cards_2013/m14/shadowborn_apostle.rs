// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowborn Apostle {B}
//! Creature — Human Cleric, 1/1
//!
//! A deck can have any number of cards named Shadowborn Apostle.
//! {B}, Sacrifice six creatures named Shadowborn Apostle: Search your library for a Demon creature
//! card, put it onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread e75297b18f63, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowbornApostle
    .abilities(&[
        Ability::ANY_NUMBER_IN_DECK,
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_n(
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Named("Shadowborn Apostle"),
                ]),
                6,
            )],
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Demon),
            ]),
            Found::OntoBattlefield,
        )),
    ])
    .card();
