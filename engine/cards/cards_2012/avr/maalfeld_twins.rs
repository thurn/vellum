// Generated from the card store by `just card header`: notes go below the end marker.
//! Maalfeld Twins {5}{B}
//! Creature — Zombie, 4/4
//!
//! When this creature dies, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (unread ddce9400b771, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maalfeld Twins
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::MaalfeldTwins
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ZOMBIE, 2))])
    .card()
    .creating(&[&ZOMBIE]);
