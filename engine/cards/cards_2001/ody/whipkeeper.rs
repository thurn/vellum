// Generated from the card store by `just card header`: notes go below the end marker.
//! Whipkeeper {2}{R}{R}
//! Creature — Dwarf, 1/1
//!
//! {T}: This creature deals damage to target creature equal to the damage already dealt to it this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Whipkeeper
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::DamageTakenThisTurn(&target()),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHIPKEEPER: &str = Card::Whipkeeper;

    pub const SCENARIOS: &[Scenario] = &[
        // One damage, then one more for it, then two for both: each Whipkeeper counts all that
        // was dealt before it.
        Scenario::new("Two Whipkeepers each count the damage dealt before")
            .interaction(&[Card::ProdigalSorcerer, Card::HillGiant])
            .battlefield(P0, &[WHIPKEEPER, WHIPKEEPER, Card::ProdigalSorcerer])
            .battlefield(P1, &[Card::HillGiant])
            .actions(&[
                ME.activates(Card::ProdigalSorcerer, 0),
                ME.targets(Card::HillGiant),
                Resolve,
                ME.activates(WHIPKEEPER, 0),
                ME.targets(Card::HillGiant),
                Resolve,
                THEM.controls(Card::HillGiant, 1),
                ME.activates(WHIPKEEPER, 0),
                ME.targets(Card::HillGiant),
                Resolve,
                THEM.controls(Card::HillGiant, 0),
            ]),
    ];
}
