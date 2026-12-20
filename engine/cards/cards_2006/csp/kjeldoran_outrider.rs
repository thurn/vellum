// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Outrider {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Phase draft 702bf8583e64: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KjeldoranOutrider
    .abilities(
        &[Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
