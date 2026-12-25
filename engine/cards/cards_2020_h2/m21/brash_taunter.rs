// Generated from the card store by `just card header`: notes go below the end marker.
//! Brash Taunter {4}{R}
//! Creature — Goblin, 1/1
//!
//! Indestructible
//! Whenever this creature is dealt damage, it deals that much damage to target opponent.
//! {2}{R}, {T}: This creature fights another target creature.
// End of the generated card header.
// Provisional (unread 8756c826d846, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrashTaunter
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .target(&TargetSpec::opponent())
            .effect(&Effect::DealDamage {
                to: Recipients::Players(target_player()),
                amount: Amount::Carried,
            }),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&fight(this(), target())),
    ])
    .card();
