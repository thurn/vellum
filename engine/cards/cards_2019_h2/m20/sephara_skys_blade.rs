// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephara, Sky's Blade {4}{W}{W}{W}
//! Legendary Creature — Angel, 7/7
//!
//! You may pay {W} and tap four untapped creatures you control with flying rather than pay this
//! spell's mana cost.
//! Flying, lifelink
//! Other creatures you control with flying have indestructible. (Damage and effects that say
//! "destroy" don't destroy them.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SepharaSkysBlade
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
    })])
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: mana("{W}"),
        parts: &[CostPart::tap_n(
            Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
            4,
        )],
    }])
    .card();
