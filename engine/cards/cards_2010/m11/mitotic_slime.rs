// Generated from the card store by `just card header`: notes go below the end marker.
//! Mitotic Slime {4}{G}
//! Creature — Ooze, 4/4
//!
//! When this creature dies, create two 2/2 green Ooze creature tokens. They have "When this token
//! dies, create two 1/1 green Ooze creature tokens."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Mitotic Slime
static SMALL: CardDef = Token::OozeTokenG11.card();

static LARGE: CardDef = Token::OozeTokenG22
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &SMALL, 2))])
    .card()
    .creating(&[&SMALL]);

pub static CARD: CardDef = Printed::MitoticSlime
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &LARGE, 2))])
    .card()
    .creating(&[&LARGE]);
