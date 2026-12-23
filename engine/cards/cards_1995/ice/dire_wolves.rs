// Generated from the card store by `just card header`: notes go below the end marker.
//! Dire Wolves {2}{G}
//! Creature — Wolf, 2/2
//!
//! This creature has banding as long as you control a Plains. (Any creatures with banding, and up
//! to one without, can attack in a band. Bands are blocked as a group. If any creatures with
//! banding you control are blocking or being blocked by a creature, you divide that creature's
//! combat damage, not its controller, among any of the creatures it's being blocked by or is
//! blocking.)
// End of the generated card header.
// Phase draft 6a63205b783a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DireWolves
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::BANDING)],
    })])
    .card();
