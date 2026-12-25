// Generated from the card store by `just card header`: notes go below the end marker.
//! Hasran Ogress {B}{B}
//! Creature — Ogre, 3/2
//!
//! Whenever this creature attacks, it deals 3 damage to you unless you pay {2}.
// End of the generated card header.
// Provisional (unread 5f4a041dc839, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HasranOgress
    .abilities(&[whenever_attacks(&unless_pays(
        &deal_damage_to(you(), 3),
        you(),
        mana("{2}"),
    ))])
    .card();
