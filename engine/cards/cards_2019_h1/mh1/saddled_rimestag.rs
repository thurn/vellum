// Generated from the card store by `just card header`: notes go below the end marker.
//! Saddled Rimestag {1}{G}
//! Snow Creature — Elk, 2/2
//!
//! This creature gets +2/+2 as long as you had another creature enter the battlefield under your
//! control this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_CREATURE: Filter = creature();

static ANOTHER_ENTERED: Condition = Condition::EnteredThisTurnUnder {
    players: Players::You,
    filter: &A_CREATURE,
    another: true,
};

pub static CARD: CardDef = Printed::SaddledRimestag
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(ANOTHER_ENTERED),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
