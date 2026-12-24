// Generated from the card store by `just card header`: notes go below the end marker.
//! Narstad Scrapper {5}
//! Artifact Creature — Construct, 3/3
//!
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 6bf79962101a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NarstadScrapper
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
