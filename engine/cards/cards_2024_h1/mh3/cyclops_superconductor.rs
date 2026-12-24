// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclops Superconductor {1}{U}{R}
//! Creature — Cyclops Wizard, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! When this creature dies, you may pay {E}{E}{E}. When you do, this creature deals damage equal to
//! its power to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::CyclopsSuperconductor
    .abilities(&[
        Ability::prowess(),
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 3)],
                ),
            ),
            reflexive_carrying(if_you_do(), 3, &Amount::Power(Objects::This)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .card();
