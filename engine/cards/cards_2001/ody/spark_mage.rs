// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark Mage {R}
//! Creature — Dwarf Wizard, 1/1
//!
//! Whenever this creature deals combat damage to a player, you may have this creature deal 1 damage
//! to target creature that player controls.
// End of the generated card header.
// Provisional (unread 6456255b4fca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkMage
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
