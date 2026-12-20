// Generated from the card store by `just card header`: notes go below the end marker.
//! Myr Sire {2}
//! Artifact Creature — Phyrexian Myr, 1/1
//!
//! When this creature dies, create a 1/1 colorless Phyrexian Myr artifact creature token.
// End of the generated card header.
// Phase draft ae9f71e05bd0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Myr Sire
static PHYREXIAN_MYR: CardDef = Token::PhyrexianMyrToken.card();

pub static CARD: CardDef = Printed::MyrSire
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(
        you(),
        &PHYREXIAN_MYR,
        1,
    ))])
    .card()
    .creating(&[&PHYREXIAN_MYR]);
