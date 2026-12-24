// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractal Summoning {X}{G/U}{G/U}
//! Sorcery — Lesson
//!
//! Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread d8a4ff987387, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fractal Summoning
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::FractalSummoning
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::X,
        },
    ]))])
    .card()
    .creating(&[&FRACTAL]);
