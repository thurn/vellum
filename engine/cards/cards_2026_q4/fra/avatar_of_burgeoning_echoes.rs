// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of Burgeoning Echoes {G}{U}
//! Creature — Avatar, 2/3
//!
//! Landfall — Whenever a land you control enters, empower Jace 2. (Put two loyalty counters on a
//! Jace token you control. If you don't control one, first create a blue Jace planeswalker token
//! with "[−1]: Surveil 1" and "[−3]: Draw a card.")
//! Planeswalkers you control have "[−10]: Put a +1/+1 counter on target creature for each land you
//! control."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AvatarOfBurgeoningEchoes
    .abilities(&[
        Ability::triggered(&LAND_ENTERS)
            .landfall()
            .effect(&empower_jace(Amount::Fixed(2))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::PLANESWALKER),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::loyalty(-10))
        .target(&TargetSpec::creature())
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        })])
    .card()
    .creating(&[&JACE_TOKEN]);
