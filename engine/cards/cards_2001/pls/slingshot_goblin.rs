// Generated from the card store by `just card header`: notes go below the end marker.
//! Slingshot Goblin {2}{R}
//! Creature — Goblin, 2/2
//!
//! {R}, {T}: This creature deals 2 damage to target blue creature.
// End of the generated card header.
// Phase draft dd6b7e6e2040: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlingshotGoblin
    .abilities(
        &[Ability::activated(Cost::of(mana("{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::BLUE)]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            })],
    )
    .card();
