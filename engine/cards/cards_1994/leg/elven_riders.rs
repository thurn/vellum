// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Riders {3}{G}{G}
//! Creature — Elf, 3/3
//!
//! This creature can't be blocked except by Walls and/or creatures with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenRiders
    .abilities(&[Ability::rule_change(&blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::AnyOf(&[
            Filter::Subtype(Subtype::Wall),
            Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
        ])),
    ))])
    .card();
