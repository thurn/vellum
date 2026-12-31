// Generated from the card store by `just card header`: notes go below the end marker.
//! Rime Dryad {G}
//! Creature — Dryad, 1/2
//!
//! Snow forestwalk (This creature can't be blocked as long as defending player controls a snow
//! Forest.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeDryad
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Supertypes(Supertypes::SNOW),
        ])),
    ))])
    .card();
