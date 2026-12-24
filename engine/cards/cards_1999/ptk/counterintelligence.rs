// Generated from the card store by `just card header`: notes go below the end marker.
//! Counterintelligence {2}{U}{U}
//! Sorcery
//!
//! Return one or two target creatures to their owners' hands.
// End of the generated card header.
// Phase draft 14f672c7b621: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Counterintelligence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 2))
        .effect(&return_to_hand(target()))])
    .card();
