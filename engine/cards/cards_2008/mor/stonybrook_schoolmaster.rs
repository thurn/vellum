// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonybrook Schoolmaster {2}{W}
//! Creature — Merfolk Wizard, 1/2
//!
//! Whenever this creature becomes tapped, you may create a 1/1 blue Merfolk Wizard creature token.
// End of the generated card header.
// Phase draft ce76de5a3841: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Stonybrook Schoolmaster
static MERFOLK_WIZARD: CardDef = Token::MerfolkWizardToken.card();

pub static CARD: CardDef = Printed::StonybrookSchoolmaster
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&may(you(), &create_tokens(you(), &MERFOLK_WIZARD, 1)))])
    .card()
    .creating(&[&MERFOLK_WIZARD]);
