// Generated from the card store by `just card header`: notes go below the end marker.
//! Aether Web {1}{G}
//! Enchantment — Aura
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! Enchant creature
//! Enchanted creature gets +1/+1, has reach, and can block creatures with shadow as though they
//! didn't have shadow. (Creatures with reach can block creatures with flying.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AetherWeb
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::AsUsual,
                    what: Governed::BlocksShadow(Objects::AttachedTo),
                }
            },
        )
        .in_paragraph_before(),
    ])
    .card();
