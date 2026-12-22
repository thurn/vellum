// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Lammasu {2}{W}{W}
//! Creature — Lammasu, 5/5
//!
//! Flying
//! When this creature enters, target opponent creates a 4/4 black Horror creature token.
// End of the generated card header.
// Phase draft f9e58f46428e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hunted Lammasu
use vellum_card::SpecIx;
static HORROR: CardDef = Token::HorrorToken.card();

pub static CARD: CardDef = Printed::HuntedLammasu
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(Players::Target(SpecIx::new(0)), &HORROR, 1))])
    .card()
    .creating(&[&HORROR]);
