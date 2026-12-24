// Generated from the card store by `just card header`: notes go below the end marker.
//! Hellkite Whelp {4}{R}
//! Creature — Dragon, 3/3
//!
//! Flying
//! Whenever this creature attacks, it deals 1 damage to target creature defending player controls.
// End of the generated card header.
// Provisional (unread cc6b32c1c9da, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellkiteWhelp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(1),
        })])
    .card();
