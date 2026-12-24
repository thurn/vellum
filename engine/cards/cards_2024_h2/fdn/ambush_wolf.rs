// Generated from the card store by `just card header`: notes go below the end marker.
//! Ambush Wolf {2}{G}
//! Creature — Wolf, 4/2
//!
//! Flash (You may cast this spell any time you could cast an instant.)
//! When this creature enters, exile up to one target card from a graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmbushWolf
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&exile(target()))])
    .card();
