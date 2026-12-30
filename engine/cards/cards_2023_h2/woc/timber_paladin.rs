// Generated from the card store by `just card header`: notes go below the end marker.
//! Timber Paladin {1}{G}
//! Artifact Creature — Knight, 1/1
//!
//! As long as this creature is enchanted by exactly one Aura, it has base power and toughness 3/3.
//! As long as this creature is enchanted by exactly two Auras, it has base power and toughness 5/5
//! and vigilance.
//! As long as this creature is enchanted by three or more Auras, it has base power and toughness
//! 10/10, vigilance, and trample.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberPaladin
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                Comparison::Equal,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(3),
                &Amount::Fixed(3),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                Comparison::Equal,
                Amount::Fixed(2),
            )),
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Subtype(Subtype::Aura),
                    Filter::AttachedTo(&Objects::This),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE)),
            ],
        }),
    ])
    .card();
