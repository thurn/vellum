// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromium {2}{W}{W}{U}{U}{B}{B}
//! Legendary Creature — Elder Dragon, 7/7
//!
//! Flying
//! Rampage 2 (Whenever this creature becomes blocked, it gets +2/+2 until end of turn for each
//! creature blocking it beyond the first.)
//! At the beginning of your upkeep, sacrifice Chromium unless you pay {W}{U}{B}.
// End of the generated card header.
// Provisional (unread 27188bed769b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::Chromium
        .keywords(Keywords::FLYING)
        .abilities(&[
            Ability::rampage(2),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{W}{U}{B}"))),
        ])
        .card();
