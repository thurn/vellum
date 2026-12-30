// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of Nel Toth {5}{B}{B}
//! Creature — Zombie Dragon, 6/6
//!
//! Flying
//! You may cast this creature from your graveyard by paying {B}{B} and sacrificing two creatures
//! rather than paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScourgeOfNelToth
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::FromGraveyardAlt {
        cost: mana("{B}{B}"),
        parts: &[CostPart::sacrifice_n(creature(), 2)],
    }])
    .card();
