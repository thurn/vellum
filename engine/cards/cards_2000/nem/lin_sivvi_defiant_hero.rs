// Generated from the card store by `just card header`: notes go below the end marker.
//! Lin Sivvi, Defiant Hero {1}{W}{W}
//! Legendary Creature — Human Rebel, 1/3
//!
//! {X}, {T}: Search your library for a Rebel permanent card with mana value X or less, put it onto
//! the battlefield, then shuffle.
//! {3}: Put target Rebel card from your graveyard on the bottom of your library.
// End of the generated card header.
// Provisional (unread ffdb9daef4f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LinSivviDefiantHero
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::All(&[Filter::Subtype(Subtype::Rebel), mana_value_at_most_x()]),
            ]),
            Found::OntoBattlefield,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Rebel),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Bottom)),
    ])
    .card();
