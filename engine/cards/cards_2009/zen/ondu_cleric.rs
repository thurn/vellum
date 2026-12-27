// Generated from the card store by `just card header`: notes go below the end marker.
//! Ondu Cleric {1}{W}
//! Creature — Kor Cleric Ally, 1/1
//!
//! Whenever this creature or another Ally you control enters, you may gain life equal to the number
//! of Allies you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OnduCleric
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&may(
        you(),
        &Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Ally),
                Filter::Whose(&Players::You),
            ]))),
        },
    ))])
    .card();
