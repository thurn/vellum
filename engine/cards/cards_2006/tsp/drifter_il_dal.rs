// Generated from the card store by `just card header`: notes go below the end marker.
//! Drifter il-Dal {U}
//! Creature — Human Wizard, 2/1
//!
//! Shadow (This creature can block or be blocked by only creatures with shadow.)
//! At the beginning of your upkeep, sacrifice this creature unless you pay {U}.
// End of the generated card header.
// Provisional (unread 9cdd47c382a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DrifterIlDal
        .keywords(Keywords::SHADOW)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}"))),
        ])
        .card();
