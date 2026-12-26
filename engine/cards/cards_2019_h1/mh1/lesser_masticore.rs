// Generated from the card store by `just card header`: notes go below the end marker.
//! Lesser Masticore {2}
//! Artifact Creature — Masticore, 2/2
//!
//! As an additional cost to cast this spell, discard a card.
//! {4}: This creature deals 1 damage to target creature.
//! Persist (When this creature dies, if it had no -1/-1 counters on it, return it to the
//! battlefield under its owner's control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LesserMasticore
    .additional_cost(&[CostPart::discard(Filter::Any)])
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
        Ability::persist(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
