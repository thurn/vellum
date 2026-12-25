// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Presence {3}{B}
//! Creature — Nightmare, 3/3
//!
//! Whenever a Swamp you control enters, choose one —
//! • You draw a card and you lose 1 life.
//! • This creature deals 2 damage to any target and you gain 2 life.
// End of the generated card header.
// Provisional (unread f0dfa537e657, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Swamp),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DreadPresence
    .abilities(&[
        Ability::triggered(&TRIGGER_0).choosing(&Modal::choose_one(&[
            Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
            Mode::new(
                &sequence(&[deal_damage_to_any_target(2), gain_life(you(), 2)]),
                &[TargetSpec::any_target()],
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
