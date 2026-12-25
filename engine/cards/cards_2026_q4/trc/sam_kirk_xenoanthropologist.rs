// Generated from the card store by `just card header`: notes go below the end marker.
//! Sam Kirk, Xenoanthropologist {3}{U}
//! Legendary Creature — Human Scientist, 3/3
//!
//! Whenever an opponent casts a creature spell, investigate. (Create a Clue token. It's an artifact
//! with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (unread f7f0dc4c5633, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::SamKirkXenoanthropologist
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
