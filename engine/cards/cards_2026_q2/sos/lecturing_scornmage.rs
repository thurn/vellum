// Generated from the card store by `just card header`: notes go below the end marker.
//! Lecturing Scornmage {B}
//! Creature — Human Warlock, 1/1
//!
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1
//! counter on this creature.
// End of the generated card header.
// Provisional (unread 29c51b8cbfd3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::LecturingScornmage
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
