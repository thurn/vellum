// Generated from the card store by `just card header`: notes go below the end marker.
//! Falkenrath Aristocrat {2}{B}{R}
//! Creature — Vampire Noble, 4/1
//!
//! Flying, haste
//! Sacrifice a creature: This creature gains indestructible until end of turn. If the sacrificed
//! creature was a Human, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FalkenrathAristocrat
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(creature())])).effect(&sequence(
            &[
                modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::Is(
                        Objects::Paid(CostAction::Sacrifice),
                        Filter::Subtype(Subtype::Human),
                    ),
                    &add_counters(this(), CounterKind::PlusOne, 1),
                ),
            ],
        )),
    ])
    .card();
