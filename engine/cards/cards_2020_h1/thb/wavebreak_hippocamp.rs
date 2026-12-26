// Generated from the card store by `just card header`: notes go below the end marker.
//! Wavebreak Hippocamp {2}{U}
//! Enchantment Creature — Horse Fish, 2/2
//!
//! Whenever you cast your first spell during each opponent's turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WavebreakHippocamp
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::EachOpponent))
    .effect(&draw(you(), 1))])
    .card();
