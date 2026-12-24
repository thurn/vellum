// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Mamba {1}{G}
//! Creature — Phyrexian Snake, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 95165f8356b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightMamba
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
