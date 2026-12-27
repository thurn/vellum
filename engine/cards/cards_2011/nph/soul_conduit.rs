// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Conduit {6}
//! Artifact
//!
//! {6}, {T}: Two target players exchange life totals.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulConduit
    .abilities(
        &[Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
            .effect(&Effect::ExchangeLifeBetween(target_player()))],
    )
    .card();
