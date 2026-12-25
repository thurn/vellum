// Generated from the card store by `just card header`: notes go below the end marker.
//! Caldera Pyremaw {3}{R}{R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, put a +1/+1 counter on this creature. Then this
//! creature deals damage equal to its power to target opponent.
// End of the generated card header.
// Provisional (unread b305fa4085ce, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CalderaPyremaw
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                Effect::DealDamage {
                    to: Recipients::Players(target_player()),
                    amount: Amount::Power(Objects::This),
                },
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card();
