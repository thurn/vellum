// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Familiar {2}{B}
//! Creature — Bat, 2/1
//!
//! Flying, deathtouch
//! Whenever you gain life, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 7d3390b9a10c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalakirFamiliar
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(
        &[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
