// Generated from the card store by `just card header`: notes go below the end marker.
//! Terrasymbiosis {2}{G}
//! Enchantment
//!
//! Whenever you put one or more +1/+1 counters on a creature you control, you may draw that many
//! cards. Do this only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terrasymbiosis
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                Some(CounterKind::PlusOne),
                vellum_card::Subject::A(creature_you_control()),
            )
            .whose(Players::You)
            .batched()
        },
    )
    .effect(&may(
        you(),
        &Effect::Draw {
            player: you(),
            count: Amount::Carried,
        },
    ))
    .do_only_once_each_turn()])
    .card();
