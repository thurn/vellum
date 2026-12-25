// Generated from the card store by `just card header`: notes go below the end marker.
//! Aria of Flame {2}{R}
//! Enchantment
//!
//! When this enchantment enters, each opponent gains 10 life.
//! Whenever you cast an instant or sorcery spell, put a verse counter on this enchantment, then it
//! deals damage equal to the number of verse counters on it to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 4d4b7b8c8116, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AriaOfFlame
    .abilities(&[
        when_enters(&gain_life(each_opponent(), 10)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Verse, 1),
                Effect::DealDamage {
                    to: Recipients::target(SpecIx::new(0)),
                    amount: Amount::Counters(Objects::This, CounterKind::Verse),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
