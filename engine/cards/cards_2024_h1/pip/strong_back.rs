// Generated from the card store by `just card header`: notes go below the end marker.
//! Strong Back {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Equip abilities you activate that target enchanted creature cost {3} less to activate.
//! Aura spells you cast that target enchanted creature cost {3} less to cast.
//! Enchanted creature gets +2/+2 for each Aura and Equipment attached to it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrongBack
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 3,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: Some(&Filter::OneOf(&Objects::AttachedTo)),
            },
        )),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::Targets {
                    what: &Recipients::Permanents(Objects::AttachedTo),
                    only: false,
                },
            ]),
            SpellCost::Less(3),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::AttachedTo(&Objects::AttachedTo),
                    ]))),
                ),
                &Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Aura),
                            Filter::Subtype(Subtype::Equipment),
                        ]),
                        Filter::AttachedTo(&Objects::AttachedTo),
                    ]))),
                ),
                PtSigns::Plus,
            )],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
