// Generated from the card store by `just card header`: notes go below the end marker.
//! Discombobulate {2}{U}{U}
//! Instant
//!
//! Counter target spell. Look at the top four cards of your library, then put them back in any
//! order.
// End of the generated card header.
// Provisional (unread 3ffeba51fb61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Discombobulate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[counter(target()), reorder_top(you(), 4)]))])
    .card();
