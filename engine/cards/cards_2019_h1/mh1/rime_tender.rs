// Generated from the card store by `just card header`: notes go below the end marker.
//! Rime Tender {1}{G}
//! Snow Creature — Human Druid, 2/2
//!
//! {T}: Untap another target snow permanent.
// End of the generated card header.
// Provisional (unread 67dff49944f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimeTender
    .abilities(&[Ability::activated(Cost::TAP)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Supertypes(Supertypes::SNOW)).other(),
        )
        .effect(&Effect::Untap(target()))])
    .card();
