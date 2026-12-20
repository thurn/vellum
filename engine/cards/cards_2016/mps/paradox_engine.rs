// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Engine {5}
//! Legendary Artifact
//!
//! Whenever you cast a spell, untap all nonland permanents you control.
// End of the generated card header.
// Phase draft bb34496c4fff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParadoxEngine
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any)).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ])),
        )),
    ])
    .card();
