// Generated from the card store by `just card header`: notes go below the end marker.
//! Take into Custody {U}
//! Instant
//!
//! Tap target creature. It doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 874d795602d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TakeIntoCustody
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .card();
