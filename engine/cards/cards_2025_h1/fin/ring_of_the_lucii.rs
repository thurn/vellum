// Generated from the card store by `just card header`: notes go below the end marker.
//! Ring of the Lucii {4}
//! Legendary Artifact
//!
//! {T}: Add {C}{C}.
//! {2}, {T}, Pay 1 life: Tap target nonland permanent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RingOfTheLucii
    .abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::Life(1)]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&Effect::Tap(target())),
    ])
    .card();
