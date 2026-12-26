// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Hunter {3}{B}
//! Creature — Horror, 3/4
//!
//! Whenever an opponent casts or copies an instant or sorcery spell, they lose 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MageHunter
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::EachOpponent, instant_or_sorcery()) },
    )
    .effect(&lose_life(Players::ThatPlayer, 1))])
    .card();
