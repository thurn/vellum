// Generated from the card store by `just card header`: notes go below the end marker.
//! Impending Disaster {1}{R}
//! Enchantment
//!
//! At the beginning of your upkeep, if there are seven or more lands on the battlefield, sacrifice
//! this enchantment and destroy all lands.
// End of the generated card header.
// Provisional (unread ebb15da9890c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImpendingDisaster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(7),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                destroy(permanents(Filter::Types(Types::LAND))),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
