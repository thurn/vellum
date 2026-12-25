// Generated from the card store by `just card header`: notes go below the end marker.
//! Shrine of Burning Rage {2}
//! Artifact
//!
//! At the beginning of your upkeep and whenever you cast a red spell, put a charge counter on this
//! artifact.
//! {3}, {T}, Sacrifice this artifact: It deals damage equal to the number of charge counters on it
//! to any target.
// End of the generated card header.
// Provisional (unread 1dc08a9de5e6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;
const EVENT_TRIGGER_0: Trigger = Trigger::casts(Players::You, Filter::Colors(Colors::RED));
const EVENT_TRIGGER_1: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::You).also(&EVENT_TRIGGER_0);

pub static CARD: CardDef = Printed::ShrineOfBurningRage
    .abilities(&[
        Ability::triggered(&EVENT_TRIGGER_1).effect(&add_counters(this(), CounterKind::Charge, 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Counters(Objects::This, CounterKind::Charge),
            }),
    ])
    .card();
