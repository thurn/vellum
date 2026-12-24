// Generated from the card store by `just card header`: notes go below the end marker.
//! Retreat to Kazandu {2}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Put a +1/+1 counter on target creature.
//! • You gain 2 life.
// End of the generated card header.
// Provisional (unread 2691a485e9d5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RetreatToKazandu
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
            Mode::new(&gain_life(you(), 2), &[]),
        ]))
        .landfall()])
    .card();
