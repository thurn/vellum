// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Engine {5}
//! Legendary Artifact
//!
//! Whenever you cast a spell, untap all nonland permanents you control.
// End of the generated card header.
// Provisional (unread bb34496c4fff, rulings, ui): `just set debt` says what is left to settle.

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
