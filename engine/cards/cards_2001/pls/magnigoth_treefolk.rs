// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnigoth Treefolk {4}{G}
//! Creature — Treefolk, 2/6
//!
//! Domain — For each basic land type among lands you control, this creature has landwalk of that
//! type. (It can't be blocked as long as defending player controls a land of that type.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagnigothTreefolk
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Plains),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::PLAINSWALK)],
        })
        .domain(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::ISLANDWALK)],
        })
        .domain(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Swamp),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::SWAMPWALK)],
        })
        .domain(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mountain),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::MOUNTAINWALK)],
        })
        .domain(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Forest),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FORESTWALK)],
        })
        .domain(),
    ])
    .card();
