// Generated from the card store by `just card header`: notes go below the end marker.
//! Hekma Sentinels {2}{U}
//! Creature — Human Cleric, 2/3
//!
//! Whenever you cycle or discard a card, this creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread dcc7fb662243, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HekmaSentinels
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
