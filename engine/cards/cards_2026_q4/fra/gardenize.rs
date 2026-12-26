// Generated from the card store by `just card header`: notes go below the end marker.
//! Gardenize {1}{G}{G}
//! Enchantment
//!
//! Whenever a creature you control dies, put a charge counter on this enchantment.
//! At the beginning of your first main phase, add {G} for each charge counter on this enchantment.
// End of the generated card header.
// Provisional (unread 56254fc8209c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::Gardenize
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &add_mana_of_kind(
                you(),
                ManaColor::Green,
                Amount::Counters(Objects::This, CounterKind::Charge),
            ),
        ),
    ])
    .card();
