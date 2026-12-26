// Generated from the card store by `just card header`: notes go below the end marker.
//! Shalai, Voice of Plenty {3}{W}
//! Legendary Creature — Angel, 3/4
//!
//! Flying
//! You, planeswalkers you control, and other creatures you control have hexproof.
//! {4}{G}{G}: Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShalaiVoiceOfPlenty
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })
        .in_paragraph_before(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(creature_you_control())),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        })
        .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{4}{G}{G}"))).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
