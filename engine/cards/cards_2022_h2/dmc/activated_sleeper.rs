// Generated from the card store by `just card header`: notes go below the end marker.
//! Activated Sleeper {2}{B}
//! Creature — Phyrexian Shapeshifter, 0/0
//!
//! Flash
//! You may have this creature enter as a copy of any creature card in a graveyard that was put
//! there from the battlefield this turn, except it's a Phyrexian in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ActivatedSleeper
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy_of_card(
        &Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ]),
        Some(ExceptIx::new(0)),
        None,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Phyrexian)])])
    .card();
