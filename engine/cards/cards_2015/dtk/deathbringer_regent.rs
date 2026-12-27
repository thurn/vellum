// Generated from the card store by `just card header`: notes go below the end marker.
//! Deathbringer Regent {5}{B}{B}
//! Creature — Dragon, 5/6
//!
//! Flying
//! When this creature enters, if you cast it from your hand and there are five or more other
//! creatures on the battlefield, destroy all other creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeathbringerRegent
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::All(&[
            Condition::CastFrom(Objects::This, Zone::Hand),
            Condition::Compare(
                Amount::Count(&Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
        ]))
        .effect(&destroy(Objects::Other(&permanents(Filter::Types(
            Types::CREATURE,
        )))))])
    .card();
