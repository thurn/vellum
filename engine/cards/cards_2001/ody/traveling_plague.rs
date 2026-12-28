// Generated from the card store by `just card header`: notes go below the end marker.
//! Traveling Plague {3}{B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of each upkeep, put a plague counter on this Aura.
//! Enchanted creature gets -1/-1 for each plague counter on this Aura.
//! When enchanted creature leaves the battlefield, that creature's controller returns this Aura
//! from its owner's graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TravelingPlague
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&add_counters(this(), CounterKind::Plague, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Plague),
                &Amount::Counters(Objects::This, CounterKind::Plague),
                PtSigns::Minus,
            )],
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Leaves,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&put_onto_battlefield(&onto_battlefield_under(
            Objects::ThisIn(Zone::Graveyard),
            Players::ControllerOf(Objects::TriggeredOn),
        ))),
    ])
    .card();
