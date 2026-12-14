// Generated from the card store by `just card header`: notes go below the end marker.
//! Grumgully, the Generous {1}{R}{G}
//! Legendary Creature — Goblin Shaman, 3/3
//!
//! Each other non-Human creature you control enters with an additional +1/+1 counter on it.
// End of the generated card header.

use crate::prelude::*;

static OTHER_NON_HUMANS: Filter = Filter::All(&[
    creature(),
    Filter::Not(&Filter::Subtype(Subtype::Human)),
    yours(),
]);

pub static CARD: CardDef = Printed::GrumgullyTheGenerous
    .abilities(&[Ability::replacing(
        &Replacement::others_enter_with_counters(
            &OTHER_NON_HUMANS,
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
