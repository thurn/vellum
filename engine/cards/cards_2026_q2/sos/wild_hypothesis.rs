// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Hypothesis {X}{G}
//! Sorcery
//!
//! Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it.
//! Surveil 2. (Look at the top two cards of your library, then put any number of them into your
//! graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (unread 2da960c88347, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wild Hypothesis
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::WildHypothesis
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::X,
        },
        surveil(you(), 2),
    ]))])
    .card()
    .creating(&[&FRACTAL]);
