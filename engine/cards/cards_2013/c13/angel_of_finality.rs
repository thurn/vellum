// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Finality {3}{W}
//! Creature — Angel, 3/4
//!
//! Flying
//! When this creature enters, exile target player's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfFinality
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::player())
        .effect(&exile(graveyard_of(&target_player())))])
    .card();
