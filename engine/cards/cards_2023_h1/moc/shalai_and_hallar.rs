// Generated from the card store by `just card header`: notes go below the end marker.
//! Shalai and Hallar {1}{R}{G}{W}
//! Legendary Creature — Angel Elf, 3/3
//!
//! Flying, vigilance
//! Whenever one or more +1/+1 counters are put on a creature you control, Shalai and Hallar deals
//! that much damage to target opponent.
// End of the generated card header.
// Provisional (unread dccc9360772f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::counters_put(
    Some(CounterKind::PlusOne),
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
)
.batched();

pub static CARD: CardDef = Printed::ShalaiAndHallar
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Carried,
        })])
    .card();
