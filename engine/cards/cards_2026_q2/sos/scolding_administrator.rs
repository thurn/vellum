// Generated from the card store by `just card header`: notes go below the end marker.
//! Scolding Administrator {W}{B}
//! Creature — Dwarf Cleric, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, put a +1/+1
//! counter on this creature.
//! When this creature dies, if it had counters on it, put those counters on up to one target
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REPARTEE: Trigger = Trigger::casts(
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

pub static CARD: CardDef = Printed::ScoldingAdministrator
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&REPARTEE).effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Repartee")])
    .card();
