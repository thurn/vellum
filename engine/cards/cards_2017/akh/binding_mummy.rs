// Generated from the card store by `just card header`: notes go below the end marker.
//! Binding Mummy {1}{W}
//! Creature — Zombie, 2/2
//!
//! Whenever another Zombie you control enters, you may tap target artifact or creature.
// End of the generated card header.
// Provisional (unread 5692707dedcb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::BindingMummy
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&may(you(), &Effect::Tap(target())))])
    .card();
