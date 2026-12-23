// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyline Scout {1}{W}
//! Creature — Human Scout, 2/1
//!
//! Whenever this creature attacks, you may pay {1}{W}. If you do, it gains flying until end of
//! turn.
// End of the generated card header.
// Phase draft 58d2527da55a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkylineScout
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay(you(), mana("{1}{W}")),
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
