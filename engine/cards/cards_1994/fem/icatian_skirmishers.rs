// Generated from the card store by `just card header`: notes go below the end marker.
//! Icatian Skirmishers {3}{W}
//! Creature — Human Soldier, 1/1
//!
//! First strike; banding (Any creatures with banding, and up to one without, can attack in a band.
//! Bands are blocked as a group. If any creatures with banding you control are blocking or being
//! blocked by a creature, you divide that creature's combat damage, not its controller, among any
//! of the creatures it's being blocked by or is blocking.)
//! Whenever this creature attacks, all creatures banded with it gain first strike until end of
//! turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IcatianSkirmishers
    .keywords(Keywords::BANDING.union(Keywords::FIRST_STRIKE))
    .abilities(&[whenever_attacks(&modify(
        Objects::Matching(&Objects::BandedWith(&Objects::This), Filter::Attacking),
        &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
