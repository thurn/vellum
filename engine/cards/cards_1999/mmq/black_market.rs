// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Market {3}{B}{B}
//! Enchantment
//!
//! Whenever a creature dies, put a charge counter on this enchantment.
//! At the beginning of your first main phase, add {B} for each charge counter on this enchantment.
// End of the generated card header.
// Provisional (unread 660fafa8e50c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackMarket
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &add_mana_of_kind(
                you(),
                ManaColor::Black,
                Amount::Counters(Objects::This, CounterKind::Charge),
            ),
        ),
    ])
    .card();
