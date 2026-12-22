// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Dragon {3}{R}{R}
//! Creature — Dragon, 6/6
//!
//! Flying, haste
//! When this creature enters, target opponent creates three 2/2 white Knight creature tokens with
//! first strike.
// End of the generated card header.
// Phase draft 09932ad359fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hunted Dragon
use vellum_card::SpecIx;
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::FIRST_STRIKE).card();

pub static CARD: CardDef = Printed::HuntedDragon
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(Players::Target(SpecIx::new(0)), &KNIGHT, 3))])
    .card()
    .creating(&[&KNIGHT]);
