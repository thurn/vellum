// Generated from the card store by `just card header`: notes go below the end marker.
//! Remorseful Cleric {1}{W}
//! Creature — Spirit Cleric, 2/1
//!
//! Flying
//! Sacrifice this creature: Exile target player's graveyard.
// End of the generated card header.
// Provisional (unread 8f6d10912b21, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RemorsefulCleric
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::player())
        .effect(&exile(graveyard_of(&target_player())))])
    .card();
