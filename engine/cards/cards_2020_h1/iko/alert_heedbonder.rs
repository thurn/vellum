// Generated from the card store by `just card header`: notes go below the end marker.
//! Alert Heedbonder {1}{G/W}{G/W}
//! Creature — Human Scout, 2/4
//!
//! Vigilance
//! At the beginning of your end step, you gain 1 life for each creature you control with vigilance.
// End of the generated card header.
// Phase draft 69a9cea170e1: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlertHeedbonder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::VIGILANCE),
            ]))),
        }),
    ])
    .card();
