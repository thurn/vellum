// Generated from the card store by `just card header`: notes go below the end marker.
//! Baton of Morale {2}
//! Artifact
//!
//! {2}: Target creature gains banding until end of turn. (Any creatures with banding, and up to one
//! without, can attack in a band. Bands are blocked as a group. If any creatures with banding a
//! player controls are blocking or being blocked by a creature, that player divides that creature's
//! combat damage, not its controller, among any of the creatures it's being blocked by or is
//! blocking.)
// End of the generated card header.
// Phase draft ab40bd7642f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatonOfMorale
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::BANDING)],
            Duration::EndOfTurn,
        ))])
    .card();
