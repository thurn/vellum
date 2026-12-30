// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm King's Thunder {X}{R}{R}{R}
//! Instant
//!
//! When you next cast an instant or sorcery spell this turn, copy that spell X times. You may
//! choose new targets for the copies.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormKingsThunder
    .abilities(&[
        Ability::spell().effect(&delay_carrying(1, Amount::X)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()).next_this_turn())
            .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Carried)),
    ])
    .card();
