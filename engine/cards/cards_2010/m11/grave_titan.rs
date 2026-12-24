// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Titan {4}{B}{B}
//! Creature — Giant, 6/6
//!
//! Deathtouch
//! Whenever this creature enters or attacks, create two 2/2 black Zombie creature tokens.
// End of the generated card header.
// Provisional (unread 758d0bca810f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Grave Titan
static ZOMBIE: CardDef = Token::ZombieToken.card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &ZOMBIE, 2);

pub static CARD: CardDef = Printed::GraveTitan
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
    ])
    .card()
    .creating(&[&ZOMBIE]);
