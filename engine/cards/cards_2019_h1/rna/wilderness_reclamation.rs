// Generated from the card store by `just card header`: notes go below the end marker.
//! Wilderness Reclamation {3}{G}
//! Enchantment
//!
//! At the beginning of your end step, untap all lands you control.
// End of the generated card header.
// Phase draft 51534c45e2d4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildernessReclamation
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
