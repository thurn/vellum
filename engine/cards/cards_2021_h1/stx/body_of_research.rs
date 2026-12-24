// Generated from the card store by `just card header`: notes go below the end marker.
//! Body of Research {G}{G}{G}{U}{U}{U}
//! Sorcery
//!
//! Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the
//! number of cards in your library.
// End of the generated card header.
// Provisional (unread 5742291aae03, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Body of Research
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::BodyOfResearch
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&cards_in(Zone::Library, &Players::You, Filter::Any)),
        },
    ]))])
    .card()
    .creating(&[&FRACTAL]);
