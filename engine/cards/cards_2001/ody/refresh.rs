// Generated from the card store by `just card header`: notes go below the end marker.
//! Refresh {2}{G}
//! Instant
//!
//! Regenerate target creature.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 2acef4ce511f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Refresh
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[regenerate(target()), draw(you(), 1)]))])
    .card();
