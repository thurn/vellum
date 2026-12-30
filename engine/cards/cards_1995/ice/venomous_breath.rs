// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Breath {3}{G}
//! Instant
//!
//! Choose target creature. At this turn's next end of combat, destroy all creatures that blocked or
//! were blocked by it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VenomousBreath
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&delay_with(1, target())),
        Ability::triggered(
            &Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next_this_turn(),
        )
        .effect(&destroy(Objects::BlockedOrWasBlockedByThisTurn(
            &carried_object(),
        ))),
    ])
    .card();
