// Generated from the card store by `just card header`: notes go below the end marker.
//! Bosh, Iron Golem {8}
//! Legendary Artifact Creature — Golem, 6/7
//!
//! Trample
//! {3}{R}, Sacrifice an artifact: Bosh deals damage equal to the sacrificed artifact's mana value
//! to any target.
// End of the generated card header.
// Phase draft 451b871341a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::BoshIronGolem
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{R}"),
        &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
