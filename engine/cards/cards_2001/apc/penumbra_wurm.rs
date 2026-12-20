// Generated from the card store by `just card header`: notes go below the end marker.
//! Penumbra Wurm {5}{G}{G}
//! Creature — Wurm, 6/6
//!
//! Trample
//! When this creature dies, create a 6/6 black Wurm creature token with trample.
// End of the generated card header.
// Phase draft 33d10dd7b0ee: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Penumbra Wurm
static WURM: CardDef = Token::WurmTokenB.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::PenumbraWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &WURM, 1))])
    .card()
    .creating(&[&WURM]);
