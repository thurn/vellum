// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashling, the Extinguisher {2}{B}{B}
//! Legendary Creature — Elemental Shaman, 4/4
//!
//! Whenever Ashling deals combat damage to a player, choose target creature that player controls.
//! The player sacrifices that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshlingTheExtinguisher
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sacrifice(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
