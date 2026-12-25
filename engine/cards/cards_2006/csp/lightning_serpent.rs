// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Serpent {X}{R}
//! Creature — Elemental Serpent, 2/1
//!
//! Trample, haste
//! This creature enters with X +1/+0 counters on it.
//! At the beginning of the end step, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 5cf15dce6558, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningSerpent
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOnePlusZero,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
