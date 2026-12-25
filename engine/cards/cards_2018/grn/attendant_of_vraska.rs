// Generated from the card store by `just card header`: notes go below the end marker.
//! Attendant of Vraska {1}{B}{G}
//! Creature — Zombie Soldier, 3/3
//!
//! When this creature dies, if you control a Vraska planeswalker, you gain life equal to this
//! creature's power.
// End of the generated card header.
// Provisional (unread d3362c39c7c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AttendantOfVraska
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Vraska),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        })])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
