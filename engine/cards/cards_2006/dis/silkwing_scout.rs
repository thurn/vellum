// Generated from the card store by `just card header`: notes go below the end marker.
//! Silkwing Scout {2}{U}
//! Creature — Faerie Scout, 2/1
//!
//! Flying
//! {G}, Sacrifice this creature: Search your library for a basic land card, put that card onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 5ec3eea3a010, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilkwingScout
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE])).effect(&search(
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
