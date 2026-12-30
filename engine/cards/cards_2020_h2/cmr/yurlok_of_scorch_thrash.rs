// Generated from the card store by `just card header`: notes go below the end marker.
//! Yurlok of Scorch Thrash {1}{B}{R}{G}
//! Legendary Creature — Lizard Shaman, 4/4
//!
//! Vigilance
//! A player losing unspent mana causes that player to lose that much life.
//! {1}, {T}: Each player adds {B}{R}{G}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YurlokOfScorchThrash
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::UNSPENT_MANA_LOSES_LIFE),
            when: When::AsUsual,
        }),
        Ability::mana_of_then(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
            // The activator's mana is a part of its own, which a payment plans with.
            &sequence(&[
                Effect::Mana(ManaGain::Product { player: you() }),
                Effect::Mana(ManaGain::Product {
                    player: each_opponent(),
                }),
            ]),
        ),
    ])
    .card();
