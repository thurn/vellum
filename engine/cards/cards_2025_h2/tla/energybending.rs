// Generated from the card store by `just card header`: notes go below the end marker.
//! Energybending {2}
//! Instant — Lesson
//!
//! Lands you control gain all basic land types until end of turn.
//! Draw a card.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Energybending
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[Filter::Types(Types::LAND), yours()])),
            &[Modification::AddEveryBasicLandType],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
