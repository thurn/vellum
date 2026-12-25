// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant-Man, Gargantuan Genius {3}{G}{G}
//! Legendary Creature — Human Scientist Hero, 6/6
//!
//! Reach
//! At the beginning of your first main phase, add {G} for each creature you control with power 4 or
//! greater.
// End of the generated card header.
// Provisional (unread ed829f76b266, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantManGargantuanGenius
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &add_mana_of_kind(
                you(),
                ManaColor::Green,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_least(4),
                ]))),
            ),
        ),
    ])
    .card();
