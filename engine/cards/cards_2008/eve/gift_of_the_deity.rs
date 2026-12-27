// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of the Deity {4}{B/G}
//! Enchantment — Aura
//!
//! Enchant creature
//! As long as enchanted creature is black, it gets +1/+1 and has deathtouch. (Any amount of damage
//! it deals to a creature is enough to destroy that creature.)
//! As long as enchanted creature is green, it gets +1/+1 and all creatures able to block it do so.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiftOfTheDeity
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::BLACK),
            )),
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Colors(Colors::GREEN),
            )),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustBlock(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(
            Objects::AttachedTo,
            Filter::Colors(Colors::GREEN),
        )),
    ])
    .card();
