// Generated from the card store by `just card header`: notes go below the end marker.
//! Indomitable Archangel {2}{W}{W}
//! Creature — Angel, 4/4
//!
//! Flying
//! Metalcraft — Artifacts you control have shroud as long as you control three or more artifacts.
//! (An artifact with shroud can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread a2786029f4b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndomitableArchangel
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Metalcraft")])
    .card();
