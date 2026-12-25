// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Rig {4}
//! Artifact Creature — Construct, 4/4
//!
//! Trample
//! This creature attacks each combat if able.
//! Whenever this creature is dealt damage, flip a coin. If you lose the flip, sacrifice this
//! creature.
//! When this creature dies, flip a coin. If you lose the flip, it deals 4 damage to each creature
//! and each player.
// End of the generated card header.
// Provisional (unread b24ee7085f7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileRig
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_lose_the_flip(), &sacrifice(this())),
        ])),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            flip_coin(you()),
            if_then(
                if_you_lose_the_flip(),
                &Effect::DealDamage {
                    to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(4),
                },
            ),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::Name)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
