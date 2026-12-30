// Generated from the card store by `just card header`: notes go below the end marker.
//! Super State {7}
//! Legendary Enchantment — Aura
//!
//! Enchant creature you control
//! Enchanted creature has base power and toughness 9/9 and has flying, first strike, trample, and
//! haste.
//! Whenever enchanted creature deals combat damage to an opponent, it deals that much damage to
//! each other opponent.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo};

/// The opponents other than the one dealt combat damage.
const OTHER_OPPONENTS: Players = Players::Who(
    &Players::EachOther(&Players::You),
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

pub static CARD: CardDef = Printed::SuperState
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
                Modification::AddKeywords(
                    Keywords::FLYING
                        .union(Keywords::FIRST_STRIKE)
                        .union(Keywords::TRAMPLE)
                        .union(Keywords::HASTE),
                ),
            ],
        }),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::DealsDamage {
                    dealing: Dealing::Combat,
                    to: DealtTo::Player,
                    at_least: None,
                    exactly_toughness: false,
                },
                vellum_card::Subject::AttachedTo,
            )
            .whose(Players::EachOpponent),
        )
        .effect(&Effect::DealDamageFrom {
            from: Objects::TriggeredOn,
            to: Recipients::Players(OTHER_OPPONENTS),
            amount: Amount::Carried,
        }),
    ])
    .card();
