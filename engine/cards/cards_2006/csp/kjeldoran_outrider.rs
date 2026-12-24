// Generated from the card store by `just card header`: notes go below the end marker.
//! Kjeldoran Outrider {1}{W}
//! Creature — Human Soldier, 2/2
//!
//! {W}: This creature gets +0/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 702bf8583e64, rulings, ui): `just set debt` says what is left to settle.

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
