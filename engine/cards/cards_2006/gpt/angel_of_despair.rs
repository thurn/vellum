// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Despair {3}{W}{W}{B}{B}
//! Creature — Angel, 5/5
//!
//! Flying
//! When this creature enters, destroy target permanent.
// End of the generated card header.
// Provisional (unread 8b87972f928b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfDespair
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&destroy(target()))])
    .card();
