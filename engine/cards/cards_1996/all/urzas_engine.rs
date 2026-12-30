// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza's Engine {5}
//! Artifact Creature — Juggernaut, 1/5
//!
//! Trample
//! {3}: This creature gains banding until end of turn. (Any creatures with banding, and up to one
//! without, can attack in a band. Bands are blocked as a group. If any creatures with banding you
//! control are blocking or being blocked by a creature, you divide that creature's combat damage,
//! not its controller, among any of the creatures it's being blocked by or is blocking.)
//! {3}: Attacking creatures banded with this creature gain trample until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzasEngine
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::BANDING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&modify(
            Objects::Matching(&Objects::BandedWith(&Objects::This), Filter::Attacking),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
