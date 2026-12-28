// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormscale Anarch {2}{R}{R}
//! Creature — Lizard Shaman, 2/2
//!
//! {2}{R}, Discard a card at random: This creature deals 2 damage to any target. If the discarded
//! card was multicolored, this creature deals 4 damage instead.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormscaleAnarch
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::any_target())
            .effect(&if_else(
                Condition::Is(Objects::Paid(CostAction::Discard), Filter::Multicolored),
                &deal_damage_to_any_target(4),
                &deal_damage_to_any_target(2),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
