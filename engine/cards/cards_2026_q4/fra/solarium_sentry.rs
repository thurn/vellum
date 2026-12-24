// Generated from the card store by `just card header`: notes go below the end marker.
//! Solarium Sentry {G}{W}
//! Creature — Cat Soldier, 3/3
//!
//! Whenever an opponent casts a spell with mana value 2 or less, you gain 2 life.
// End of the generated card header.
// Provisional (unread 0711c1b89da1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolariumSentry
    .abilities(&[Ability::triggered(
        &const { Trigger::casts(Players::EachOpponent, mana_value_at_most(2)) },
    )
    .effect(&gain_life(you(), 2))])
    .card();
