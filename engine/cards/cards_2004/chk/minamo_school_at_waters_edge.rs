// Generated from the card store by `just card header`: notes go below the end marker.
//! Minamo, School at Water's Edge
//! Legendary Land
//!
//! {T}: Add {U}.
//! {U}, {T}: Untap target legendary permanent.
// End of the generated card header.
// Provisional (unread d6671e976edf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MinamoSchoolAtWatersEdge
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Supertypes(Supertypes::LEGENDARY),
            ))
            .effect(&Effect::Untap(target())),
    ])
    .card();
