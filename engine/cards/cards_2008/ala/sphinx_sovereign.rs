// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx Sovereign {4}{W}{U}{U}{B}
//! Artifact Creature — Sphinx, 6/6
//!
//! Flying
//! At the beginning of your end step, you gain 3 life if this creature is untapped. Otherwise, each
//! opponent loses 3 life.
// End of the generated card header.
// Provisional (unread 0d8dce20e6b6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphinxSovereign
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&if_else(
            Condition::Is(this(), Filter::Not(&Filter::Tapped)),
            &gain_life(you(), 3),
            &lose_life(each_opponent(), 3),
        )),
    ])
    .card();
