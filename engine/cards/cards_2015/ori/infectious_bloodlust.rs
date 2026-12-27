// Generated from the card store by `just card header`: notes go below the end marker.
//! Infectious Bloodlust {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+1, has haste, and attacks each combat if able.
//! When enchanted creature dies, you may search your library for a card named Infectious Bloodlust,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfectiousBloodlust
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        })
        .in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(
            you(),
            &search(
                you(),
                Filter::Named("Infectious Bloodlust"),
                Found::RevealToHand,
            ),
        )),
    ])
    .wordings(&[Wording::of(3).refers(&[(2, Reference::It), (3, Reference::It)])])
    .card();
