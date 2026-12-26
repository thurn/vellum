// Generated from the card store by `just card header`: notes go below the end marker.
//! Fighter Class {R}{W}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! When this Class enters, search your library for an Equipment card, reveal it, put it into your
//! hand, then shuffle.
//! {1}{R}{W}: Level 2
//! Equip abilities you activate cost {2} less to activate.
//! {3}{R}{W}: Level 3
//! Whenever a creature you control attacks, up to one target creature blocks it this combat if
//! able.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FighterClass
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::Subtype(Subtype::Equipment),
            Found::RevealToHand,
        )),
        Ability::level(2, Cost::mana(mana("{1}{R}{W}"))),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 2,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Equip,
                targeting: None,
            },
        ))
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{3}{R}{W}"))),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Attacks,
            vellum_card::Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .at_class_level(3)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: Objects::TriggeredOn,
                },
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
