// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted Troll {2}{G}{G}
//! Creature — Troll Warrior, 8/4
//!
//! When this creature enters, target opponent creates four 1/1 blue Faerie creature tokens with
//! flying.
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft cf546e2a4ec1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hunted Troll
use vellum_card::SpecIx;
static FAERIE: CardDef = Token::FaerieToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HuntedTroll
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&create_tokens(Players::Target(SpecIx::new(0)), &FAERIE, 4)),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
    ])
    .card()
    .creating(&[&FAERIE]);
