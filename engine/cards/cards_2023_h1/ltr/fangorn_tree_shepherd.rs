// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangorn, Tree Shepherd {4}{G}{G}{G}
//! Legendary Creature — Treefolk, 4/10
//!
//! Treefolk you control have vigilance.
//! Whenever one or more Treefolk you control attack, add twice that much {G}.
//! You don't lose unspent green mana as steps and phases end.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_TREEFOLK: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Treefolk), yours()]));

pub static CARD: CardDef = Printed::FangornTreeShepherd
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: YOUR_TREEFOLK,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::Subtype(Subtype::Treefolk),
            Declared::at_least(1),
        ))
        .effect(&add_mana_of_kind(
            you(),
            ManaColor::Green,
            Amount::Times(2, &Amount::Carried),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Green)),
            when: When::AsUsual,
        }),
    ])
    .card();
