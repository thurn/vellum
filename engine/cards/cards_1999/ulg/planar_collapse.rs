// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Collapse {1}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, if there are four or more creatures on the battlefield,
//! sacrifice this enchantment and destroy all creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 05298d8317a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarCollapse
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                destroy_without_regeneration(permanents(Filter::Types(Types::CREATURE))),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
