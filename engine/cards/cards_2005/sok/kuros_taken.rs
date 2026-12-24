// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuro's Taken {1}{B}
//! Creature — Rat Samurai, 1/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! {1}{B}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 7e59238483fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KurosTaken
    .abilities(&[
        Ability::bushido(1),
        Ability::activated(Cost::mana(mana("{1}{B}"))).effect(&regenerate(this())),
    ])
    .card();
