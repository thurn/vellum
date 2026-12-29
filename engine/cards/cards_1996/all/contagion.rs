// Generated from the card store by `just card header`: notes go below the end marker.
//! Contagion {3}{B}{B}
//! Instant
//!
//! You may pay 1 life and exile a black card from your hand rather than pay this spell's mana cost.
//! Distribute two -2/-1 counters among one or two target creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Contagion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&distribute_counters(CounterKind::MinusTwoMinusOne, 2))])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[
            CostPart::Life(1),
            CostPart::exile(1, Zone::Hand, Filter::Colors(Colors::BLACK)),
        ],
    }])
    .card();
