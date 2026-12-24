// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg War Marshal {1}{R}
//! Creature — Goblin Warrior, 1/1
//!
//! Echo {1}{R} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! When this creature enters or dies, create a 1/1 red Goblin creature token.
// End of the generated card header.
// Phase draft 6e8d76d7dff6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Mogg War Marshal
static GOBLIN: CardDef = Token::GoblinTokenR11.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &GOBLIN, 1);

pub static CARD: CardDef = Printed::MoggWarMarshal
    .abilities(&[
        Ability::echo(mana("{1}{R}")),
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&GOBLIN]);
