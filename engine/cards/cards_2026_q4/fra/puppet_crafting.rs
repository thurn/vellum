// Generated from the card store by `just card header`: notes go below the end marker.
//! Puppet Crafting {1}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or non-Aura enchantment
//! Enchanted permanent is a Construct creature with base power and toughness 5/5 in addition to its
//! other types.
//! {4}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PuppetCrafting
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Not(&Filter::Subtype(Subtype::Aura)),
            ]),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                Modification::AddSubtype(Subtype::Construct),
            ],
        }),
        Ability::activated(Cost::mana(mana("{4}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
