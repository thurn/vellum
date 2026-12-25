// Generated from the card store by `just card header`: notes go below the end marker.
//! Predictive Preparations {1}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each of one or two target creatures.
//! Flashback {3}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 647dd566fe98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PredictivePreparations
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}"),
        parts: &[],
    }])
    .card();
