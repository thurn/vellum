// Generated from the card store by `just card header`: notes go below the end marker.
//! Larder Zombie {U}
//! Creature — Zombie, 1/3
//!
//! Defender
//! Tap three untapped creatures you control: Surveil 1. (Look at the top card of your library. You
//! may put that card into your graveyard.)
// End of the generated card header.
// Provisional (unread 18826f1bfa9d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::LarderZombie
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Tap,
        Chosen {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .effect(&surveil(you(), 1))])
    .card();
