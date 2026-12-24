// Generated from the card store by `just card header`: notes go below the end marker.
//! Grixis Slavedriver {5}{B}
//! Creature — Zombie Giant, 4/4
//!
//! When this creature leaves the battlefield, create a 2/2 black Zombie creature token.
//! Unearth {3}{B} ({3}{B}: Return this card from your graveyard to the battlefield. It gains haste.
//! Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth
//! only as a sorcery.)
// End of the generated card header.
// Phase draft ca8bda05c1a6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Grixis Slavedriver
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::GrixisSlavedriver
    .abilities(&[
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::unearth(mana("{3}{B}"), 2),
        Ability::unearth_exile(),
    ])
    .card()
    .creating(&[&ZOMBIE]);
