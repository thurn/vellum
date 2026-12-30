// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Giganotosaurus {5}{B}{G}
//! Creature — Dinosaur, 10/10
//!
//! {10}{B}{G}: Monstrosity 10. This ability costs {1} less to activate for each creature with power
//! 4 or greater your opponents control. (If this creature isn't monstrous, put ten +1/+1 counters
//! on it and it becomes monstrous.)
//! When this creature becomes monstrous, destroy all artifacts and creatures other than this
//! creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimGiganotosaurus
    .abilities(&[
        Ability::activated(Cost::mana(mana("{10}{B}{G}")))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                creature(),
                power_at_least(4),
                Filter::Whose(&Players::EachOpponent),
            ]))))
            .effect(&monstrosity(10)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS).effect(&destroy(Objects::Other(
            &permanents(Filter::Types(Types::ARTIFACT.union(Types::CREATURE))),
        ))),
    ])
    .card();
