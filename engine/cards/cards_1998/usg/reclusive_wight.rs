// Generated from the card store by `just card header`: notes go below the end marker.
//! Reclusive Wight {3}{B}
//! Creature — Zombie Minion, 4/4
//!
//! At the beginning of your upkeep, if you control another nonland permanent, sacrifice this
//! creature.
// End of the generated card header.
// Provisional (unread 75010e68176f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReclusiveWight
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sacrifice(this())),
    ])
    .card();
