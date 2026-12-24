// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterstorm {2}{R}{R}
//! Sorcery
//!
//! Destroy all artifacts. They can't be regenerated.
// End of the generated card header.
// Provisional (unread d9181c1e1d90, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Shatterstorm
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::Types(
            Types::ARTIFACT,
        )))),
    ])
    .card();
