// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherscale Wurm {4}{G}{G}
//! Creature — Wurm, 9/9
//!
//! Whenever this creature blocks or becomes blocked by a creature, that creature gains wither until
//! end of turn. (It deals damage to creatures in the form of -1/-1 counters.)
//! Whenever this creature deals damage to an opponent, remove all -1/-1 counters from it.
// End of the generated card header.
// Provisional (unread 84f2cac43281, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherscaleWurm
    .abilities(&[
        Ability::triggered(
            &const { Trigger::blocks_or_becomes_blocked_by(&Filter::Types(Types::CREATURE)) },
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::AddKeywords(Keywords::WITHER)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::MinusOne),
                count: Amount::Counters(this(), CounterKind::MinusOne),
                up_to: false,
            },
        )),
    ])
    .card();
