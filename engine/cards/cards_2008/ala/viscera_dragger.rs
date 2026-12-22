// Generated from the card store by `just card header`: notes go below the end marker.
//! Viscera Dragger {3}{B}
//! Creature — Zombie Ogre Warrior, 3/3
//!
//! Cycling {2} ({2}, Discard this card: Draw a card.)
//! Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft 29b4f8163de0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisceraDragger
    .abilities(&[
        Ability::cycling(mana("{2}")),
        Ability::unearth(mana("{1}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
