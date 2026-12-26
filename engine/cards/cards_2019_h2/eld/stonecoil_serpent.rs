// Generated from the card store by `just card header`: notes go below the end marker.
//! Stonecoil Serpent {X}
//! Artifact Creature — Snake, 0/0
//!
//! Reach, trample, protection from multicolored
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 03d8f7f9595f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StonecoilSerpent
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
        }),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
