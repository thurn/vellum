// Generated from the card store by `just card header`: notes go below the end marker.
//! Simulacrum Shaper {1}{G}{G}
//! Creature — Elf Druid, 2/2
//!
//! When this creature enters, you may search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
//! When this creature dies, draw a card.
// End of the generated card header.
// Provisional (unread 6d12fb5c156e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimulacrumShaper
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::OntoBattlefieldTapped,
            ),
        )),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
