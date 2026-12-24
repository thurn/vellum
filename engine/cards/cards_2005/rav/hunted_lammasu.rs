// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Lammasu {2}{W}{W}
//! Creature — Lammasu, 5/5
//!
//! Flying
//! When this creature enters, target opponent creates a 4/4 black Horror creature token.
// End of the generated card header.
// Provisional (unread f9e58f46428e, rulings, ui): `just set debt` says what is left to settle.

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
