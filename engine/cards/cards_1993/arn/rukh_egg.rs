// Generated from the card store by `just card header`: notes go below the end marker.
//! Rukh Egg {3}{R}
//! Creature — Bird Egg, 0/3
//!
//! When this creature dies, create a 4/4 red Bird creature token with flying at the beginning of
//! the next end step.
// End of the generated card header.
// Provisional (unread 9661651b2420, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static BIRD: CardDef = unprinted_token(
    "Bird Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Bird]),
    Colors::RED,
    Some((4, 4)),
)
.keywords(Keywords::FLYING)
.card();

pub static CARD: CardDef = Printed::RukhEgg
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&create_tokens(you(), &BIRD, 1)),
    ])
    .card()
    .creating(&[&BIRD]);
