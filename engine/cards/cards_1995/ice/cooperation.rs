// Generated from the card store by `just card header`: notes go below the end marker.
//! Cooperation {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has banding. (Any creatures with banding, and up to one without, can attack
//! in a band. Bands are blocked as a group. If any creatures with banding a player controls are
//! blocking or being blocked by a creature, that player divides that creature's combat damage, not
//! its controller, among any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Phase draft b909b17385a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cooperation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::BANDING)],
        }),
    ])
    .card();
