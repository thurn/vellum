// Generated from the card store by `just card header`: notes go below the end marker.
//! Sakura-Tribe Elder {1}{G}
//! Creature — Snake Shaman, 1/1
//!
//! Sacrifice this creature: Search your library for a basic land card, put that card onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 971ba0243ede, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SakuraTribeElder
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
