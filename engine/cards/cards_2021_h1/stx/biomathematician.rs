// Generated from the card store by `just card header`: notes go below the end marker.
//! Biomathematician {1}{G}{U}
//! Creature — Human Wizard, 2/2
//!
//! When this creature enters, create a 0/0 green and blue Fractal creature token. Put a +1/+1
//! counter on each Fractal you control.
// End of the generated card header.
// Phase draft 2216cd09362a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Biomathematician
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::Biomathematician
    .abilities(&[when_enters(&sequence(&[
        create_tokens(you(), &FRACTAL, 1),
        add_counters(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Fractal),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
    ]))])
    .card()
    .creating(&[&FRACTAL]);
