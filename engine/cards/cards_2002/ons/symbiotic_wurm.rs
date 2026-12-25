// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiotic Wurm {5}{G}{G}{G}
//! Creature — Wurm, 7/7
//!
//! When this creature dies, create seven 1/1 green Insect creature tokens.
// End of the generated card header.
// Provisional (unread 93ec277ab8aa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Symbiotic Wurm
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::SymbioticWurm
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &INSECT, 7))])
    .card()
    .creating(&[&INSECT]);
