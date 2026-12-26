// Generated from the card store by `just card header`: notes go below the end marker.
//! Knights of Thorn {3}{W}
//! Creature — Human Knight, 2/2
//!
//! Protection from red; banding (Any creatures with banding, and up to one without, can attack in a
//! band. Bands are blocked as a group. If any creatures with banding you control are blocking or
//! being blocked by a creature, you divide that creature's combat damage, not its controller, among
//! any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (unread a1834d6df074, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KnightsOfThorn
    .keywords(Keywords::BANDING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
    })])
    .card();
