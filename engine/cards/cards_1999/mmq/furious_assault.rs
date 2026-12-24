// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Assault {2}{R}
//! Enchantment
//!
//! Whenever you cast a creature spell, this enchantment deals 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Provisional (unread 5b37de28eb8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousAssault
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(1))])
    .card();
