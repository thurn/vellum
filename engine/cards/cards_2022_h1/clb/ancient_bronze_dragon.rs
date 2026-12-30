// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Bronze Dragon {5}{G}{G}
//! Creature — Elder Dragon, 7/7
//!
//! Flying
//! Whenever this creature deals combat damage to a player, roll a d20. When you do, put X +1/+1
//! counters on each of up to two target creatures, where X is the result.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientBronzeDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::roll_d(20, &[]),
            reflexive_always_carrying(1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to(2, TargetKind::Permanent, creature()))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Carried,
            }),
    ])
    .card();
