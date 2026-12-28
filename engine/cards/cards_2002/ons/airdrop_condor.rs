// Generated from the card store by `just card header`: notes go below the end marker.
//! Airdrop Condor {4}{R}
//! Creature — Bird, 2/2
//!
//! Flying
//! {1}{R}, Sacrifice a Goblin creature: This creature deals damage equal to the sacrificed
//! creature's power to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AirdropCondor
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Goblin),
        ]))],
    ))
    .target(&TargetSpec::any_target())
    .effect(&Effect::DealDamage {
        to: Recipients::target(SpecIx::new(0)),
        amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
    })])
    .card();
