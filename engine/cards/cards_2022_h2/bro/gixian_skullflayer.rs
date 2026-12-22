// Generated from the card store by `just card header`: notes go below the end marker.
//! Gixian Skullflayer {2}{B}
//! Creature — Phyrexian Human Assassin, 2/3
//!
//! At the beginning of your upkeep, if there are three or more creature cards in your graveyard,
//! put a +1/+1 counter on this creature.
// End of the generated card header.
// Phase draft 3d7b03659220: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GixianSkullflayer
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card();
