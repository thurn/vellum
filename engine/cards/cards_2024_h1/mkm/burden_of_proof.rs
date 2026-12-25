// Generated from the card store by `just card header`: notes go below the end marker.
//! Burden of Proof {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets +2/+2 as long as it's a Detective you control. Otherwise, it has base
//! power and toughness 1/1 and can't block Detectives.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "As long as it's a Detective you control."
const YOUR_DETECTIVE: Condition = Condition::Is(
    Objects::AttachedTo,
    Filter::All(&[Filter::Subtype(Subtype::Detective), yours()]),
);

const OTHERWISE: Condition = Condition::Not(&YOUR_DETECTIVE);

pub static CARD: CardDef = Printed::BurdenOfProof
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(YOUR_DETECTIVE),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(OTHERWISE),
            modifications: &[Modification::SetBasePt(
                &Amount::Fixed(1),
                &Amount::Fixed(1),
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlocksOnly {
                blockers: Objects::AttachedTo,
                attackers: &Filter::Not(&Filter::Subtype(Subtype::Detective)),
            },
            when: When::AsUsual,
        })
        .only_if(&OTHERWISE),
    ])
    .card();
