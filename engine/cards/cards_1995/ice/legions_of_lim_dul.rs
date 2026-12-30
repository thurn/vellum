// Generated from the card store by `just card header`: notes go below the end marker.
//! Legions of Lim-Dûl {1}{B}{B}
//! Creature — Zombie, 2/3
//!
//! Snow swampwalk (This creature can't be blocked as long as defending player controls a snow
//! Swamp.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LegionsOfLimDul
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::SNOW),
            Filter::Subtype(Subtype::Swamp),
        ])),
    ))])
    .card();
