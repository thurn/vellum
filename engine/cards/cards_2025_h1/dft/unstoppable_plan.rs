// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstoppable Plan {2}{U}
//! Enchantment
//!
//! At the beginning of your end step, untap all nonland permanents you control.
// End of the generated card header.
// Phase draft 13810c342575: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstoppablePlan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
