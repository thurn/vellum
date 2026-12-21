// Generated from the card store by `just card header`: notes go below the end marker.
//! Wriggling Grub {1}{B}
//! Creature — Worm, 1/1
//!
//! When this creature dies, create two 1/1 black and green Worm creature tokens.
// End of the generated card header.
// Phase draft 6f8a276c4268: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Wriggling Grub
static WORM: CardDef = Token::WormToken.card();

pub static CARD: CardDef = Printed::WrigglingGrub
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &WORM, 2))])
    .card()
    .creating(&[&WORM]);
