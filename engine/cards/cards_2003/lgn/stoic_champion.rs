// Generated from the card store by `just card header`: notes go below the end marker.
//! Stoic Champion {W}{W}
//! Creature — Human Soldier, 2/2
//!
//! Whenever a player cycles a card, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Phase draft 18e1d601598d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoicChampion
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();
