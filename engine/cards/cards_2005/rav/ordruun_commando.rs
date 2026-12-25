// Generated from the card store by `just card header`: notes go below the end marker.
//! Ordruun Commando {3}{R}
//! Creature — Minotaur Soldier, 4/1
//!
//! {W}: Prevent the next 1 damage that would be dealt to this creature this turn.
// End of the generated card header.
// Provisional (unread 352970d1c0b5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrdruunCommando
    .abilities(&[Ability::activated(Cost::mana(mana("{W}")))
        .effect(&prevent_next_damage(Recipients::Permanents(this()), 1))])
    .card();
