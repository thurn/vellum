// Generated from the card store by `just card header`: notes go below the end marker.
//! Synchronized Spellcraft {4}{R}
//! Instant
//!
//! Synchronized Spellcraft deals 4 damage to target creature and X damage to that creature's
//! controller, where X is the number of creatures in your party. (Your party consists of up to one
//! each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SynchronizedSpellcraft
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Permanents(target()), Amount::Fixed(4)),
                (
                    Recipients::Players(controller_of(target())),
                    Amount::Party(Players::You),
                ),
            ],
        }))])
    .card();
