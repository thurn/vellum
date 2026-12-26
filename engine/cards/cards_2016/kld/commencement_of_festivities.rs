// Generated from the card store by `just card header`: notes go below the end marker.
//! Commencement of Festivities {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt to players this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommencementOfFestivities
    .abilities(&[Ability::spell().effect(&prevent_combat_to_players())])
    .card();
