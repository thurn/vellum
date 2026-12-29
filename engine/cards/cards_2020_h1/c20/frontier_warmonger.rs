// Generated from the card store by `just card header`: notes go below the end marker.
//! Frontier Warmonger {3}{R}
//! Creature — Human Warrior, 4/4
//!
//! Whenever one or more creatures attack one of your opponents or a planeswalker they control,
//! those creatures gain menace until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrontierWarmonger
    .abilities(&[Ability::triggered(
        &const { Trigger::attack_group_at_opponent_or_planeswalkers(Filter::Any) },
    )
    .effect(&modify(
        Objects::Carried,
        &[Modification::AddKeywords(Keywords::MENACE)],
        Duration::EndOfTurn,
    ))])
    .card();
