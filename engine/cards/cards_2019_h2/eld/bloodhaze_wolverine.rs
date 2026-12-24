// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodhaze Wolverine {1}{R}
//! Creature — Wolverine, 2/1
//!
//! Whenever you draw your second card each turn, this creature gets +1/+1 and gains first strike
//! until end of turn.
// End of the generated card header.
// Provisional (unread 5697ccec4004, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodhazeWolverine
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
