// Generated from the card store by `just card header`: notes go below the end marker.
//! Loading Zone {3}{G}
//! Enchantment
//!
//! If one or more counters would be put on a creature, Spacecraft, or Planet you control, twice
//! that many of each of those kinds of counters are put on it instead.
//! Warp {G} (You may cast this card from your hand for its warp cost. Exile this enchantment at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature, Spacecraft, or Planet you control".
const DOUBLED: Filter = Filter::All(&[
    Filter::AnyOf(&[
        creature(),
        Filter::Subtype(Subtype::Spacecraft),
        Filter::Subtype(Subtype::Planet),
    ]),
    yours(),
]);

pub static CARD: CardDef = Printed::LoadingZone
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &DOUBLED,
        None,
        false,
        Rewrite::Multiply(2),
    ))])
    .casting(&[CastingOption::Warp(mana("{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
