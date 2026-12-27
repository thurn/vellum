// Generated from the card store by `just card header`: notes go below the end marker.
//! Enigma Sphinx {4}{W}{U}{B}
//! Artifact Creature — Sphinx, 5/4
//!
//! Flying
//! When this creature is put into your graveyard from the battlefield, put it into your library
//! third from the top.
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnigmaSphinx
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(
            &const { Trigger::put_into_graveyard(Players::You, Some(Zone::Battlefield)) },
        )
        .effect(&put_into_library(that_card(), LibraryPosition::FromTop(3))),
        Ability::cascade(),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
