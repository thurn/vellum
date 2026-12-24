// Generated from the card store by `just card header`: notes go below the end marker.
//! Siege Zombie {1}{B}
//! Creature — Zombie, 2/2
//!
//! Tap three untapped creatures you control: Each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread d5725dbabd28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SiegeZombie
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .effect(&lose_life(each_opponent(), 1))])
    .card();
