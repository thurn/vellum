// Generated from the card store by `just card header`: notes go below the end marker.
//! Order of the Golden Cricket {1}{W}
//! Creature — Kithkin Knight, 2/2
//!
//! Whenever this creature attacks, you may pay {W}. If you do, it gains flying until end of turn.
// End of the generated card header.
// Phase draft 78c3343e3a01: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrderOfTheGoldenCricket
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay(you(), mana("{W}")),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
