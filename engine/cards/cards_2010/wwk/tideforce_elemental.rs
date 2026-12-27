// Generated from the card store by `just card header`: notes go below the end marker.
//! Tideforce Elemental {2}{U}
//! Creature — Elemental, 2/1
//!
//! {U}, {T}: You may tap or untap another target creature.
//! Landfall — Whenever a land you control enters, you may untap this creature.
// End of the generated card header.
// Provisional (unread 4fcaf485dd4b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TideforceElemental
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            )),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
