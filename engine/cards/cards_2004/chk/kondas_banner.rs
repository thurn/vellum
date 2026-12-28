// Generated from the card store by `just card header`: notes go below the end marker.
//! Konda's Banner {2}
//! Legendary Artifact — Equipment
//!
//! Konda's Banner can be attached only to a legendary creature.
//! Creatures that share a color with equipped creature get +1/+1.
//! Creatures that share a creature type with equipped creature get +1/+1.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KondasBanner
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: you(),
            what: Governed::OfPermanents {
                permanents: this(),
                rule: PermanentRule::AttachedOnlyTo(&Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ])),
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SharesColorWithObjects(&Objects::AttachedTo),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::SharesCreatureTypeWithObjects(&Objects::AttachedTo),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
