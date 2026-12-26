// Generated from the card store by `just card header`: notes go below the end marker.
//! Nexus of Fate {5}{U}{U}
//! Instant
//!
//! Take an extra turn after this one.
//! If Nexus of Fate would be put into a graveyard from anywhere, reveal Nexus of Fate and shuffle
//! it into its owner's library instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NexusOfFate
    .abilities(&[
        Ability::spell().effect(&extra_turn(you())),
        Ability::replacing(&Replacement::this_shuffled_instead(Zone::Graveyard)).everywhere(),
    ])
    .card();
