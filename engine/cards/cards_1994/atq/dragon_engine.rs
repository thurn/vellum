// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Engine {3}
//! Artifact Creature — Dragon Construct, 1/3
//!
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f2d66a26d298, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonEngine
    .abilities(
        &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
