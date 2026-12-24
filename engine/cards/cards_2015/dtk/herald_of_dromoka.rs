// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Dromoka {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! Vigilance
//! Other Warrior creatures you control have vigilance.
// End of the generated card header.
// Provisional (unread bff024c97741, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfDromoka
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
