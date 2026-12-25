// Generated from the card store by `just card header`: notes go below the end marker.
//! Fractal Anomaly {U}
//! Instant
//!
//! Create a 0/0 green and blue Fractal creature token and put X +1/+1 counters on it, where X is
//! the number of cards you've drawn this turn.
// End of the generated card header.
// Provisional (unread d034bb5f3714, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fractal Anomaly
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::FractalAnomaly
    .abilities(&[Ability::spell()
        .where_x()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[
            create_tokens(you(), &FRACTAL, 1),
            Effect::AddCounters {
                objects: those(),
                kind: CounterKind::PlusOne,
                count: Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            },
        ]))])
    .card()
    .creating(&[&FRACTAL]);
