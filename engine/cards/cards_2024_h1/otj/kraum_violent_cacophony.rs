// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraum, Violent Cacophony {2}{U}{R}
//! Legendary Creature — Zombie Horror, 2/3
//!
//! Flying
//! Whenever you cast your second spell each turn, put a +1/+1 counter on Kraum and draw a card.
// End of the generated card header.
// Provisional (unread fe781fadd26d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraumViolentCacophony
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .effect(&sequence(&[
        add_counters(this(), CounterKind::PlusOne, 1),
        draw(you(), 1),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
