// Generated from the card store by `just card header`: notes go below the end marker.
//! Case the Joint {3}{U}
//! Instant
//!
//! Draw two cards, then look at the top card of each player's library.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseTheJoint
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        look_at(you(), top_of_library(&Players::EachPlayer, 1)),
    ]))])
    .card();
