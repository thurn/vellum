// Generated from the card store by `just card header`: notes go below the end marker.
//! Snow Fortress {5}
//! Artifact Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {1}: This creature gets +1/+0 until end of turn.
//! {1}: This creature gets +0/+1 until end of turn.
//! {3}: This creature deals 1 damage to target creature without flying that's attacking you.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnowFortress
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{3}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                Filter::AttackingPlayer(&Players::You),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
