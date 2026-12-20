// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Mamba {1}{G}
//! Creature — Phyrexian Snake, 1/1
//!
//! Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in
//! the form of poison counters.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 95165f8356b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightMamba
    .keywords(Keywords::INFECT)
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
