// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Bulwark {1}
//! Artifact Creature — Golem, 0/3
//!
//! Defender
//! {2}: Until end of turn, target creature with defender gains haste, can attack as though it
//! didn't have defender, and assigns combat damage equal to its toughness rather than its power.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::WalkingBulwark
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Keywords(Keywords::DEFENDER),
        ])))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            Effect::ChangeRule {
                rule: &attack_despite_defender(target()),
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule: &assigns_combat_damage(target(), Assigns::Toughness),
                duration: Duration::EndOfTurn,
            },
        ]))
        .as_a_sorcery()])
    .card();
