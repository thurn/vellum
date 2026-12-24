// Generated from the card store by `just card header`: notes go below the end marker.
//! Emmara, Soul of the Accord {G}{W}
//! Legendary Creature — Elf Cleric, 2/2
//!
//! Whenever Emmara becomes tapped, create a 1/1 white Soldier creature token with lifelink.
// End of the generated card header.
// Provisional (unread 4134124327c6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Emmara, Soul of the Accord
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::EmmaraSoulOfTheAccord
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&create_tokens(you(), &SOLDIER, 1)),
    ])
    .card()
    .creating(&[&SOLDIER]);
