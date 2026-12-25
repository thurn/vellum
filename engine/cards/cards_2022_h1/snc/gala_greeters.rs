// Generated from the card store by `just card header`: notes go below the end marker.
//! Gala Greeters {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this
//! turn —
//! • Put a +1/+1 counter on this creature.
//! • Create a tapped Treasure token.
//! • You gain 2 life.
// End of the generated card header.
// Provisional (unread 7b8dba20a87e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GalaGreeters
    .abilities(&[Ability::triggered(&TRIGGER_0).choosing(&Modal::choose(
        ModeCount::ONE_UNCHOSEN_THIS_TURN,
        &[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(&create_tapped_tokens(you(), &TREASURE, 1), &[]),
            Mode::new(&gain_life(you(), 2), &[]),
        ],
    ))])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card()
    .creating(&[&TREASURE]);
