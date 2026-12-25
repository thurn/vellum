// Generated from the card store by `just card header`: notes go below the end marker.
//! Akroma's Devoted {3}{W}
//! Creature — Human Cleric, 2/4
//!
//! Cleric creatures have vigilance.
// End of the generated card header.
// Provisional (unread 1b72f471ecf6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AkromasDevoted
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Cleric),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
