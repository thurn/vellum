// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet Conjurer {1}{B}
//! Artifact Creature — Human Wizard, 1/2
//!
//! {U}, {T}: Create a 0/1 blue Homunculus artifact creature token.
//! At the beginning of your upkeep, sacrifice a Homunculus.
// End of the generated card header.
// Phase draft 9c05c5a6ecc1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Puppet Conjurer
static HOMUNCULUS: CardDef = Token::HomunculusToken.card();

pub static CARD: CardDef = Printed::PuppetConjurer
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &HOMUNCULUS,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
            &sacrifice_chosen(you(), Filter::Subtype(Subtype::Homunculus), 1),
        ),
    ])
    .card()
    .creating(&[&HOMUNCULUS]);
