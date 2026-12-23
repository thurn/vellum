// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Kingdom General {3}{G}
//! Creature — Human Soldier Ally, 2/2
//!
//! When this creature enters, earthbend 2. (Target land you control becomes a 0/0 creature with
//! haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to
//! the battlefield tapped.)
//! Whenever you put one or more +1/+1 counters on a creature, you may gain that much life. Do this
//! only once each turn.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthKingdomGeneral
    .abilities(&[
        when_enters(&earthbend(target(), Amount::Fixed(2))).target(&earthbend_target()),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::PlusOne),
                    vellum_card::Subject::A(creature()),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&may(
            you(),
            &Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ))
        .do_only_once_each_turn(),
    ])
    .card();
