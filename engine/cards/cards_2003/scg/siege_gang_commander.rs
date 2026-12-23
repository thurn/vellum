// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege-Gang Commander {3}{R}{R}
//! Creature — Goblin, 2/2
//!
//! When this creature enters, create three 1/1 red Goblin creature tokens.
//! {1}{R}, Sacrifice a Goblin: This creature deals 2 damage to any target.
// End of the generated card header.
// Phase draft 6ad97ec97961: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Siege-Gang Commander
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::SiegeGangCommander
    .abilities(&[
        when_enters(&create_tokens(you(), &GOBLIN, 3)),
        Ability::activated(Cost::of(
            mana("{1}{R}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Goblin))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2)),
    ])
    .card()
    .creating(&[&GOBLIN]);
