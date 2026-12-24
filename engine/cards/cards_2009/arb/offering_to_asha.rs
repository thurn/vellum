// Generated from the card store by `just card header`: notes go below the end marker.
//! Offering to Asha {2}{W}{U}
//! Instant
//!
//! Counter target spell unless its controller pays {4}. You gain 4 life.
// End of the generated card header.
// Provisional (unread 793ad1598878, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OfferingToAsha
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{4}")),
            gain_life(you(), 4),
        ]))])
    .card();
