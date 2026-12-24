// Generated from the card store by `just card header`: notes go below the end marker.
//! Slingshot Goblin {2}{R}
//! Creature — Goblin, 2/2
//!
//! {R}, {T}: This creature deals 2 damage to target blue creature.
// End of the generated card header.
// Provisional (unread dd6b7e6e2040, rulings, ui): `just set debt` says what is left to settle.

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
