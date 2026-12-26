// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Insight {2}{W}{U}
//! Instant
//!
//! Draw two cards.
//! Addendum — If you cast this spell during your main phase, you gain 2 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::SphinxsInsight
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        if_then(ADDENDUM, &gain_life(you(), 2)),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
