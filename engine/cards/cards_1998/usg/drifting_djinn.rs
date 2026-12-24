// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifting Djinn {4}{U}{U}
//! Creature — Djinn, 5/5
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1}{U}.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e44c490f6308, rulings, ui): `just set debt` says what is left to settle.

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
