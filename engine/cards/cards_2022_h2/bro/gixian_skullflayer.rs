// Generated from the card store by `just card header`: notes go below the end marker.
//! Gixian Skullflayer {2}{B}
//! Creature — Phyrexian Human Assassin, 2/3
//!
//! At the beginning of your upkeep, if there are three or more creature cards in your graveyard,
//! put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 3d7b03659220, rulings, ui): `just set debt` says what is left to settle.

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
