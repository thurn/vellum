// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Archon {4}{W}{W}{W}
//! Creature — Archon, 7/7
//!
//! Flying
//! {X}: Prevent the next X damage that would be dealt to you this turn. If damage is prevented this
//! way, this creature deals that much damage to target player or planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{AbilityIx, Prevention, SpecIx};

pub static CARD: CardDef = Printed::VengefulArchon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{X}")))
            .target(&TargetSpec::one(
                TargetKind::PermanentOrPlayer,
                Filter::Types(Types::PLANESWALKER),
            ))
            .effect(&Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Players(you()),
                prevention: Prevention::NextAmount(&Amount::X),
                from: None,
                side: PreventSide::To,
                combat_only: false,
                then: Some(AbilityIx::new(1)),
            })),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
