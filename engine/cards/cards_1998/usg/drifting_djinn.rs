// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifting Djinn {4}{U}{U}
//! Creature — Djinn, 5/5
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft e44c490f6308: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DriftingDjinn
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{1}{U}"))),
            Ability::cycling(mana("{2}")),
        ])
        .card();
