// Generated from the card store by `just card header`: notes go below the end marker.
//! Graceful Reprieve {1}{W}
//! Instant
//!
//! When target creature dies this turn, return that card to the battlefield under its owner's
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GracefulReprieve
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&return_to_battlefield(that_card())),
    ])
    .card();
