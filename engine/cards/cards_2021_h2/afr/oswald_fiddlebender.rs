// Generated from the card store by `just card header`: notes go below the end marker.
//! Oswald Fiddlebender {1}{W}
//! Legendary Creature — Gnome Artificer, 2/2
//!
//! Magical Tinkering — {W}, {T}, Sacrifice an artifact: Search your library for an artifact card
//! with mana value equal to 1 plus the sacrificed artifact's mana value, put it onto the
//! battlefield, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 4e2cad69f3f8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OswaldFiddlebender
    .abilities(&[Ability::activated(Cost::of(
        mana("{W}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .as_a_sorcery()
    .effect(&search(
        you(),
        Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::Plus(
                    1,
                    &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
                )),
            ),
        ]),
        Found::OntoBattlefield,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Magical Tinkering")])
    .card();
