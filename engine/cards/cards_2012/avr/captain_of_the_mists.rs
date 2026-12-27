// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain of the Mists {2}{U}
//! Creature — Human Wizard, 2/3
//!
//! Whenever another Human you control enters, untap this creature.
//! {1}{U}, {T}: You may tap or untap target permanent.
// End of the generated card header.
// Provisional (unread 25e8061aa0b2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::CaptainOfTheMists
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&Effect::Untap(this())),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
    ])
    .card();
