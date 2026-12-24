// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone-Seeder Hierophant {2}{G}{G}
//! Creature — Human Druid, 1/1
//!
//! Landfall — Whenever a land you control enters, untap this creature.
//! {T}: Untap target land.
// End of the generated card header.
// Provisional (unread 709befb1d8e0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::StoneSeederHierophant
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&Effect::Untap(this())),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
