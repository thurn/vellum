// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamewave Invoker {2}{R}
//! Creature — Goblin Mutant, 2/2
//!
//! {7}{R}: This creature deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Provisional (unread 98eb6d7ed072, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamewaveInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(5))])
    .card();
