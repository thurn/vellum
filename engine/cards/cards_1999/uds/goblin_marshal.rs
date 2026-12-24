// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Marshal {4}{R}{R}
//! Creature — Goblin Warrior, 3/3
//!
//! Echo {4}{R}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters or dies, create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Phase draft 1f66f39cb137: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Goblin Marshal
static GOBLIN: CardDef = Token::GoblinToken.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &GOBLIN, 2);

pub static CARD: CardDef = Printed::GoblinMarshal
    .abilities(&[
        Ability::echo(mana("{4}{R}{R}")),
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&GOBLIN]);
