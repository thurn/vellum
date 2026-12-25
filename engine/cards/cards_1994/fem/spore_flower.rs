// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Flower {G}{G}
//! Creature — Fungus, 0/1
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Prevent all combat damage that would be dealt
//! this turn.
// End of the generated card header.
// Provisional (unread d3b6bd9a9fc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SporeFlower
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&prevent_damage(
                    Recipients::Both(
                        Players::EachPlayer,
                        Objects::All {
                            zone: Zone::Battlefield,
                            filter: Filter::Any,
                        },
                    ),
                    Prevention::All,
                    None,
                    PreventSide::To,
                    true,
                )),
        ])
        .card();
