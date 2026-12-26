// Generated from the card store by `just card header`: notes go below the end marker.
//! Mischievous Chimera {U}{R}
//! Enchantment Creature — Chimera, 2/2
//!
//! Flying
//! Whenever you cast your first spell during each opponent's turn, this creature deals 1 damage to
//! each opponent. Scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MischievousChimera
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(1),
        },
        scry(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
