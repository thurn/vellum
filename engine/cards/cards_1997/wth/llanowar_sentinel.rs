// Generated from the card store by `just card header`: notes go below the end marker.
//! Llanowar Sentinel {2}{G}
//! Creature — Elf, 2/3
//!
//! When this creature enters, you may pay {1}{G}. If you do, search your library for a card named
//! Llanowar Sentinel, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread 62b9b957ba42, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LlanowarSentinel
    .abilities(&[when_enters(&sequence(&[
        may_pay(you(), mana("{1}{G}")),
        if_then(
            if_you_do(),
            &search(
                you(),
                Filter::Named("Llanowar Sentinel"),
                Found::ThatCardOntoBattlefield,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Card)),
    ])])
    .card();
