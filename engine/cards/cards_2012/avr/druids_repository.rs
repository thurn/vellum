// Generated from the card store by `just card header`: notes go below the end marker.
//! Druids' Repository {1}{G}{G}
//! Enchantment
//!
//! Whenever a creature you control attacks, put a charge counter on this enchantment.
//! Remove a charge counter from this enchantment: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 83f19d8bf757, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DruidsRepository
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
