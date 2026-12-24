// Generated from the card store by `just card header`: notes go below the end marker.
//! Bump in the Night {B}
//! Sorcery
//!
//! Target opponent loses 3 life.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 9876619a0455, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BumpInTheNight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&lose_life(target_player(), 3))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card();
