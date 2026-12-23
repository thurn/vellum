// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Widow, Agile Avenger {1}{R}{W}
//! Legendary Creature — Human Spy Hero, 2/2
//!
//! Menace
//! Whenever an opponent draws their second card each turn, put a +1/+1 counter on Black Widow and
//! you draw a card.
// End of the generated card header.
// Phase draft cd58fd3aae01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackWidowAgileAvenger
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 2) }).effect(
            &sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                draw(you(), 1),
            ]),
        ),
    ])
    .card();
