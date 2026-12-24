// Generated from the card store by `just card header`: notes go below the end marker.
//! Vaporous Djinn {2}{U}{U}
//! Creature — Djinn, 3/4
//!
//! Flying
//! At the beginning of your upkeep, this creature phases out unless you pay {U}{U}. (While it's
//! phased out, it's treated as though it doesn't exist. It phases in before you untap during your
//! next untap step.)
// End of the generated card header.
// Provisional (unread fd4969100d50, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::VaporousDjinn
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&phase_out(this()), you(), mana("{U}{U}"))),
        ])
        .card();
