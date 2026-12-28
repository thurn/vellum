// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Split {4}{G}{G}
//! Enchantment
//!
//! As an additional cost to cast this spell, sacrifice half the lands you control, rounded up.
//! Hexproof
//! Lands you control have "{T}: Add three mana of any one color."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicSplit
    .additional_cost(&[CostPart::sacrifice_half_up(land())])
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::tap_for_mana(ManaSet::any_color(3))])
    .card();
