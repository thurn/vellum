// Generated from the card store by `just card header`: notes go below the end marker.
//! Murderous Cut {4}{B}
//! Instant
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! Destroy target creature.
// End of the generated card header.
// Provisional (unread 972fb7ad905c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurderousCut
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
