// Generated from the card store by `just card header`: notes go below the end marker.
//! Jennifer Walters {1}{W}
//! Legendary Creature — Human Advisor Hero, 2/3
//!
//! Your opponents can't cast spells during your turn.
//! {3}{G}{W}{W}: Transform Jennifer Walters. Activate only as a sorcery.
//!
//! The Sensational She-Hulk {3}{G}{W}{W}
//! Legendary Creature — Gamma Hero, 6/6
//!
//! Reach, trample
//! Your opponents can't cast spells during your turn.
//! Whenever a creature you control is dealt damage, you may have The Sensational She-Hulk deal that
//! much damage to any target. Do this only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::JenniferWalters,
    PrintedShape::JenniferWalters,
    &[
        Printed::JenniferWalters.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::EachOpponent,
                what: Governed::CastSpells(Filter::Any),
                when: When::Never,
            })
            .only_if(&Condition::TurnOf(Players::You)),
            Ability::activated(Cost::mana(mana("{3}{G}{W}{W}")))
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
        Printed::TheSensationalSheHulk
            .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::EachOpponent,
                    what: Governed::CastSpells(Filter::Any),
                    when: When::Never,
                })
                .only_if(&Condition::TurnOf(Players::You)),
                Ability::triggered(&Trigger::is_dealt_damage(
                    vellum_card::Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    false,
                ))
                .do_only_once_each_turn()
                .target(&TargetSpec::any_target())
                .effect(&may(
                    you(),
                    &Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(0)),
                        amount: Amount::Carried,
                    },
                )),
            ]),
    ],
);
