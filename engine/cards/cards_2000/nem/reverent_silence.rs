// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverent Silence {3}{G}
//! Sorcery
//!
//! If you control a Forest, rather than pay this spell's mana cost, you may have each other player
//! gain 6 life.
//! Destroy all enchantments.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverentSilence
    .abilities(&[Ability::spell().effect(&destroy(permanents(Filter::Types(Types::ENCHANTMENT))))])
    .casting(&[CastingOption::alternative_if(
        &exists(&permanents(Filter::All(&[
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Forest),
        ]))),
        ManaCost::NONE,
        &[CostPart::EachOtherPlayerGainsLife(6)],
    )])
    .card();
