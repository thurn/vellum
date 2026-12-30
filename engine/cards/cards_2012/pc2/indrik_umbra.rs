// Generated from the card store by `just card header`: notes go below the end marker.
//! Indrik Umbra {4}{G}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4 and has first strike, and all creatures able to block it do so.
//! Umbra armor (If enchanted creature would be destroyed, instead remove all damage from it and
//! destroy this Aura.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IndrikUmbra
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::umbra_armor(),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::It)])])
    .card();
