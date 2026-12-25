// Generated from the card store by `just card header`: notes go below the end marker.
//! Spikeshot Goblin {2}{R}
//! Creature — Goblin Shaman, 1/2
//!
//! {R}, {T}: This creature deals damage equal to its power to any target.
// End of the generated card header.
// Provisional (unread c9abf4bd5d7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SpikeshotGoblin
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Power(Objects::This),
            })],
    )
    .card();
