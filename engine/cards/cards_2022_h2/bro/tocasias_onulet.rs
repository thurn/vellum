// Generated from the card store by `just card header`: notes go below the end marker.
//! Tocasia's Onulet {5}
//! Artifact Creature — Construct, 4/4
//!
//! When this creature leaves the battlefield, you gain 2 life.
//! Unearth {3}{W} ({3}{W}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Provisional (unread 1658b5bd9547, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TocasiasOnulet
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&gain_life(you(), 2)),
        Ability::unearth(mana("{3}{W}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
