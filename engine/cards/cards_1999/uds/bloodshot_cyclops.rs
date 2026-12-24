// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodshot Cyclops {5}{R}
//! Creature — Cyclops Giant, 4/4
//!
//! {T}, Sacrifice a creature: This creature deals damage equal to the sacrificed creature's power
//! to any target.
// End of the generated card header.
// Provisional (unread 5db4b2b5fc8d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BloodshotCyclops
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
