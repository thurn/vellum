// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm, Being of Bees {2}{B}
//! Legendary Creature — Insect Villain, 2/2
//!
//! Flash
//! Flying
//! Mayhem {B} (You may cast this card from your graveyard for {B} if you discarded it this turn.
//! Timing rules still apply.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmBeingOfBees
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{B}"))])
    .card();
