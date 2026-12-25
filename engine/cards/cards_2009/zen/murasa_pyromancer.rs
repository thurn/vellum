// Generated from the card store by `just card header`: notes go below the end marker.
//! Murasa Pyromancer {4}{R}{R}
//! Creature — Human Shaman Ally, 3/2
//!
//! Whenever this creature or another Ally you control enters, you may have this creature deal
//! damage to target creature equal to the number of Allies you control.
// End of the generated card header.
// Provisional (unread efde5d26c192, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MurasaPyromancer
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ))])
    .card();
