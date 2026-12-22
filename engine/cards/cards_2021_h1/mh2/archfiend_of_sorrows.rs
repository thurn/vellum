// Generated from the card store by `just card header`: notes go below the end marker.
//! Archfiend of Sorrows {5}{B}{B}
//! Creature — Demon, 4/5
//!
//! Flying
//! When this creature enters, creatures your opponents control get -2/-2 until end of turn.
//! Unearth {3}{B}{B} ({3}{B}{B}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Phase draft 1889a666549e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchfiendOfSorrows
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::unearth(mana("{3}{B}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
