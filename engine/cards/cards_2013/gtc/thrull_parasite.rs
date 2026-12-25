// Generated from the card store by `just card header`: notes go below the end marker.
//! Thrull Parasite {B}
//! Creature — Thrull, 1/1
//!
//! Extort (Whenever you cast a spell, you may pay {W/B}. If you do, each opponent loses 1 life and
//! you gain that much life.)
//! {T}, Pay 2 life: Remove a counter from target nonland permanent.
// End of the generated card header.
// Provisional (unread aff80205ec9e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrullParasite
    .abilities(&[
        Ability::EXTORT,
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&remove_any_counters(target(), 1)),
    ])
    .card();
