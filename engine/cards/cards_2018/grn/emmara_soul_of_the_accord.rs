// Generated from the card store by `just card header`: notes go below the end marker.
//! Emmara, Soul of the Accord {G}{W}
//! Legendary Creature — Elf Cleric, 2/2
//!
//! Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with lifelink.
// End of the generated card header.
// Phase draft 4134124327c6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Emmara, Soul of the Accord
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::EmmaraSoulOfTheAccord
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
