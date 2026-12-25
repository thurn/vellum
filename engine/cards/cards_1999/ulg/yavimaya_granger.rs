// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Granger {2}{G}
//! Creature — Elf, 2/2
//!
//! Echo {2}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters, you may search your library for a basic land card, put that card onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread e96156239d2f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaGranger
    .abilities(&[
        Ability::echo(mana("{2}{G}")),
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
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
