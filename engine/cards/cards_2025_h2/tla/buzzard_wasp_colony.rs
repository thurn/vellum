// Generated from the card store by `just card header`: notes go below the end marker.
//! Buzzard-Wasp Colony {3}{B}
//! Creature — Bird Insect, 2/2
//!
//! Flying
//! When this creature enters, you may sacrifice an artifact or creature. If you do, draw a card.
//! Whenever another creature you control dies, if it had counters on it, put its counters on this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACT_OR_CREATURE: Filter = Filter::Types(Types::ARTIFACT.union(Types::CREATURE));

pub static CARD: CardDef = Printed::BuzzardWaspColony
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may(you(), &sacrifice_chosen(you(), ARTIFACT_OR_CREATURE, 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::Another(creature_you_control()),
                )
            },
        )
        .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
        .effect(&put_counters_of(Objects::TriggeredOn, this())),
    ])
    .card();
