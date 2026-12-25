// Generated from the card store by `just card header`: notes go below the end marker.
//! Malcolm, the Eyes {U}{R}
//! Legendary Creature — Siren Pirate, 2/2
//!
//! Flying, haste
//! Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::MalcolmTheEyes
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&investigate())])
    .card()
    .creating(&[&crate::tokens::CLUE]);
