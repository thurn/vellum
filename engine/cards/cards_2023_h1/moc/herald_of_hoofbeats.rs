// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Hoofbeats {3}{U}
//! Creature — Human Knight, 3/3
//!
//! Horsemanship (This creature can't be blocked except by creatures with horsemanship.)
//! Other Knights you control have horsemanship.
// End of the generated card header.
// Provisional (unread ab0e53f00bf0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfHoofbeats
    .keywords(Keywords::HORSEMANSHIP)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Knight),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HORSEMANSHIP)],
    })])
    .card();
