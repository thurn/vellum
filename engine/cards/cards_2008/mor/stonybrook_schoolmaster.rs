// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonybrook Schoolmaster {2}{W}
//! Creature — Merfolk Wizard, 1/2
//!
//! Whenever this creature becomes tapped, you may create a 1/1 blue Merfolk Wizard creature token.
// End of the generated card header.
// Provisional (unread ce76de5a3841, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stonybrook Schoolmaster
static MERFOLK_WIZARD: CardDef = Token::MerfolkWizardToken.card();

pub static CARD: CardDef = Printed::StonybrookSchoolmaster
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&may(you(), &create_tokens(you(), &MERFOLK_WIZARD, 1)))])
    .card()
    .creating(&[&MERFOLK_WIZARD]);
