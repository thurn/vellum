// Generated from the card store by `just card header`: notes go below the end marker.
//! Brad Boimler, Eager Ensign {1}{W}
//! Legendary Creature — Human Officer, 2/2
//!
//! Lifelink
//! Whenever Brad Boimler becomes tapped, until end of turn, if one or more counters would be put on
//! a permanent you control, that many plus one of each of those kinds of counters are put on that
//! permanent instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXTRA: Replacement =
    Replacement::counters_put(&yours(), None, false, Rewrite::Plus(1));

pub static CARD: CardDef = Printed::BradBoimlerEagerEnsign
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::BECOMES_TAPPED)
        .effect(&replace_until(&EXTRA, Duration::EndOfTurn))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
