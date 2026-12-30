// Generated from the card store by `just card header`: notes go below the end marker.
//! Insubordination {B}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! At the beginning of the end step of enchanted creature's controller, this Aura deals 2 damage to
//! that player unless that creature attacked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Insubordination
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::ControllerOf(Objects::AttachedTo),
        ))
        .effect(&if_then(
            Condition::Not(&Condition::Is(
                Objects::AttachedTo,
                Filter::AttackedThisTurn,
            )),
            &deal_damage_to(that_player(), 2),
        )),
    ])
    .card();
