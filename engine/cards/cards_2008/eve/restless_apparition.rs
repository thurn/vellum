// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Apparition {W/B}{W/B}{W/B}
//! Creature — Spirit, 2/2
//!
//! {W/B}{W/B}{W/B}: This creature gets +3/+3 until end of turn.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (unread 9118a318e52f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessApparition
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W/B}{W/B}{W/B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(3, 3)],
            Duration::EndOfTurn,
        )),
        Ability::persist(),
    ])
    .card();
