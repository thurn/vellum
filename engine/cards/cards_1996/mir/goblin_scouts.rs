// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Scouts {3}{R}{R}
//! Sorcery
//!
//! Create three 1/1 red Goblin Scout creature tokens with mountainwalk. (They can't be blocked as
//! long as defending player controls a Mountain.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static GOBLIN_SCOUT: CardDef = unprinted_token(
    "Goblin Scout Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Goblin, Subtype::Scout]),
    Colors::RED,
    Some((1, 1)),
)
.keywords(Keywords::MOUNTAINWALK)
.card();

pub static CARD: CardDef = Printed::GoblinScouts
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN_SCOUT, 3))])
    .card()
    .creating(&[&GOBLIN_SCOUT]);
