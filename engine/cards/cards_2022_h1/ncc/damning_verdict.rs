// Generated from the card store by `just card header`: notes go below the end marker.
//! Damning Verdict {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures with no counters on them.
// End of the generated card header.
// Provisional (unread f0dc7b610a0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DamningVerdict
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&with_any_counter()),
    ]))))])
    .card();
