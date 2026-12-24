// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Greed {1}{W}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature that dealt damage this turn.
//! Draw three cards. Each opponent loses 3 life and you gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreacherousGreed
    .additional_cost(&[CostPart::sacrifice(Filter::All(&[
        creature(),
        Filter::DealtDamageAsSourceThisTurn,
    ]))])
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        lose_life(each_opponent(), 3),
        gain_life(you(), 3),
    ]))])
    .card();
