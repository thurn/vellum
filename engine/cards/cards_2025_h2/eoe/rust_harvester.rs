// Generated from the card store by `just card header`: notes go below the end marker.
//! Rust Harvester {R}
//! Artifact Creature — Robot, 1/1
//!
//! Menace
//! {2}, {T}, Exile an artifact card from your graveyard: Put a +1/+1 counter on this creature, then
//! it deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RustHarvester
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::exile(1, Zone::Graveyard, Filter::Types(Types::ARTIFACT)),
        ],
    ))
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Power(Objects::This),
        },
    ]))])
    .card();
