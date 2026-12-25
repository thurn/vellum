// Generated from the card store by `just card header`: notes go below the end marker.
//! Violent Eruption {1}{R}{R}{R}
//! Instant
//!
//! Violent Eruption deals 4 damage divided as you choose among any number of targets.
//! Madness {1}{R}{R} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 927fbeeac049, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViolentEruption
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target().range(0, 4))
            .effect(&deal_divided(4)),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{R}{R}"))])
    .card();
