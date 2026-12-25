// Generated from the card store by `just card header`: notes go below the end marker.
//! Supreme Phantom {1}{U}
//! Creature — Spirit, 1/3
//!
//! Flying
//! Other Spirits you control get +1/+1.
// End of the generated card header.
// Provisional (unread 6391a24e15eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupremePhantom
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Spirit),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
