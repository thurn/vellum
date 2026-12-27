// Generated from the card store by `just card header`: notes go below the end marker.
//! Ugin's Nexus {5}
//! Legendary Artifact
//!
//! If a player would begin an extra turn, that player skips that turn instead.
//! If Ugin's Nexus would be put into a graveyard from the battlefield, instead exile it and take an
//! extra turn after this one.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UginsNexus
    .abilities(&[
        Ability::replacing(&Replacement::skips_extra_turns(Players::EachPlayer)),
        Ability::replacing(&Replacement::EXILED_FOR_EXTRA_TURN),
    ])
    .card();
