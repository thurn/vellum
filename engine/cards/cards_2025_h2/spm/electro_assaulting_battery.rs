// Generated from the card store by `just card header`: notes go below the end marker.
//! Electro, Assaulting Battery {1}{R}{R}
//! Legendary Creature — Human Villain, 2/3
//!
//! Flying
//! You don't lose unspent red mana as steps and phases end.
//! Whenever you cast an instant or sorcery spell, add {R}.
//! When Electro leaves the battlefield, you may pay {X}. When you do, he deals X damage to target
//! player.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElectroAssaultingBattery
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Red)),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1))),
        Ability::triggered(&Trigger::LEAVES).effect(&sequence(&[
            may_pay(you(), mana("{X}")),
            reflexive_carrying(if_you_do(), 3, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::player())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
    ])
    .card();
