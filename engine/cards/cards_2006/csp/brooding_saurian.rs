// Generated from the card store by `just card header`: notes go below the end marker.
//! Brooding Saurian {2}{G}{G}
//! Creature — Lizard, 4/4
//!
//! At the beginning of each end step, each player gains control of all nontoken permanents they
//! own.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BroodingSaurian
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &for_each_object(
                permanents(nontoken()),
                &modify(
                    Objects::Each,
                    &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
                    Duration::Indefinite,
                ),
            ),
        ),
    ])
    .card();
