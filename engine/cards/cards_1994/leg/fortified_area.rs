// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortified Area {1}{W}{W}
//! Enchantment
//!
//! Wall creatures you control get +1/+0 and have banding. (Any creatures with banding, and up to
//! one without, can attack in a band. Bands are blocked as a group. If any creatures with banding
//! you control are blocking or being blocked by a creature, you divide that creature's combat
//! damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Phase draft b4c503218846: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortifiedArea
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Wall),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::BANDING),
        ],
    })])
    .card();
