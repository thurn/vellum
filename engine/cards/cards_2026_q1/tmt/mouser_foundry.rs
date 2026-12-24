// Generated from the card store by `just card header`: notes go below the end marker.
//! Mouser Foundry {1}{R}
//! Artifact
//!
//! When this artifact enters or leaves the battlefield, create a 1/1 colorless Robot artifact
//! creature token.
//! {4}{R}, Sacrifice this artifact: It deals 3 damage to target creature.
// End of the generated card header.
// Phase draft 0827085822e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mouser Foundry
static ROBOT: CardDef = Token::RobotToken.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &ROBOT, 1);

pub static CARD: CardDef = Printed::MouserFoundry
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::LEAVES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
        Ability::activated(Cost::of(mana("{4}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card()
    .creating(&[&ROBOT]);
