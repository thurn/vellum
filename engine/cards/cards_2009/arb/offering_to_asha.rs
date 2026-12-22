// Generated from the card store by `just card header`: notes go below the end marker.
//! Offering to Asha {2}{W}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {4}. You gain 4 life.
// End of the generated card header.
// Phase draft 793ad1598878: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OfferingToAsha
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{4}")),
            gain_life(you(), 4),
        ]))])
    .card();
