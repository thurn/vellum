// Generated from the card store by `just card header`: notes go below the end marker.
//! Awaken the Ancient {1}{R}{R}{R}
//! Enchantment — Aura
//!
//! Enchant Mountain
//! Enchanted Mountain is a 7/7 red Giant creature with haste. It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AwakenTheAncient
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Mountain))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(7), &Amount::Fixed(7)),
                Modification::SetColors(Colors::RED),
                Modification::AddSubtype(Subtype::Giant),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
