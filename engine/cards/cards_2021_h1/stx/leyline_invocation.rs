// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline Invocation {5}{G}
//! Sorcery
//!
//! Create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is the
//! number of lands you control.
// End of the generated card header.
// Provisional (unread 68516b4fe27e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Leyline Invocation
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::LeylineInvocation
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        Effect::AddCounters {
            objects: those(),
            kind: CounterKind::PlusOne,
            count: Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        },
    ]))])
    .card()
    .creating(&[&FRACTAL]);
