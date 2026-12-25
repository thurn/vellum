// Generated from the card store by `just card header`: notes go below the end marker.
//! Skybeast Tracker {3}{G}
//! Creature — Giant Archer, 2/4
//!
//! Reach
//! Whenever you cast a spell with mana value 5 or greater, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 3c583b2e285e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::SkybeastTracker
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::You, mana_value_at_least(5)) },
    )
    .effect(&create_tokens(you(), &FOOD, 1))])
    .card()
    .creating(&[&FOOD]);
