// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliophial {5}
//! Artifact
//!
//! Sunburst (This artifact enters with a charge counter on it for each color of mana spent to cast
//! it.)
//! {2}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it to
//! any target.
// End of the generated card header.
// Provisional (unread 0498ecef5713, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Heliophial
    .abilities(&[
        Ability::sunburst(),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
    ])
    .card();
