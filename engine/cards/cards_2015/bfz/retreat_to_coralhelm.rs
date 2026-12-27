// Generated from the card store by `just card header`: notes go below the end marker.
//! Retreat to Coralhelm {2}{U}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • You may tap or untap target creature.
//! • Scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread c6f2ec070b19, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RetreatToCoralhelm
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(
                &may(
                    you(),
                    &if_else(
                        Condition::Is(target(), Filter::Tapped),
                        &Effect::Untap(target()),
                        &Effect::Tap(target()),
                    ),
                ),
                &[TargetSpec::creature()],
            ),
            Mode::new(&scry(you(), 1), &[]),
        ]))
        .landfall()])
    .card();
