// Generated from the card store by `just card header`: notes go below the end marker.
//! Vow of Torment {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+2, has menace, and can't attack you or planeswalkers you control.
//! (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VowOfTorment
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackYouOrYourPlaneswalkers(Objects::AttachedTo),
            when: When::Never,
        })
        .in_paragraph_before(),
    ])
    .card();
