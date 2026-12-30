// Generated from the card store by `just card header`: notes go below the end marker.
//! Ensnare {3}{U}
//! Instant
//!
//! You may return two Islands you control to their owner's hand rather than pay this spell's mana
//! cost.
//! Tap all creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Ensnare
    .abilities(&[Ability::spell().effect(&Effect::Tap(permanents(Filter::Types(Types::CREATURE))))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::return_n_to_hand(
            Filter::Subtype(Subtype::Island),
            2,
        )],
    )])
    .card();
