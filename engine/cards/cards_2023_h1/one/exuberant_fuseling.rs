// Generated from the card store by `just card header`: notes go below the end marker.
//! Exuberant Fuseling {R}
//! Creature — Phyrexian Goblin Warrior, 0/1
//!
//! Trample
//! This creature gets +1/+0 for each oil counter on it.
//! When this creature enters and whenever another creature or artifact you control is put into a
//! graveyard from the battlefield, put an oil counter on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const EVENT_TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ])),
);
const EVENT_TRIGGER_1: Trigger = Trigger::ENTERS.also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::ExuberantFuseling
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Oil),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Oil, 1)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::Name)]),
    ])
    .card();
