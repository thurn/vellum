// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidden Friendship {1}{R}
//! Sorcery
//!
//! Create a 1/1 red Dinosaur creature token with haste and a 1/1 white Human Soldier creature
//! token.
// End of the generated card header.
// Provisional (unread c78058575776, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Forbidden Friendship
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::HASTE).card();
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::ForbiddenFriendship
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &DINOSAUR, 1),
        create_tokens(you(), &HUMAN_SOLDIER, 1),
    ]))])
    .card()
    .creating(&[&DINOSAUR, &HUMAN_SOLDIER]);
