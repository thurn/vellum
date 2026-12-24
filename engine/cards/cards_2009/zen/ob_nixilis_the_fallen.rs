// Generated from the card store by `just card header`: notes go below the end marker.
//! Ob Nixilis, the Fallen {3}{B}{B}
//! Legendary Creature — Demon, 3/3
//!
//! Landfall — Whenever a land you control enters, you may have target player lose 3 life. If you
//! do, put three +1/+1 counters on Ob Nixilis.
// End of the generated card header.
// Provisional (unread 059216fdf144, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ObNixilisTheFallen
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .landfall()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            may(you(), &lose_life(target_player(), 3)),
            if_then(
                Condition::Did,
                &add_counters(this(), CounterKind::PlusOne, 3),
            ),
        ]))])
    .card();
