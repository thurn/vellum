// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Emissary {1}{G}
//! Creature — Phyrexian Elf Scout, 2/1
//!
//! When this creature dies, you may search your library for a basic land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (unread 9cbbc0d5c69c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianEmissary
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
    ))])
    .card();
