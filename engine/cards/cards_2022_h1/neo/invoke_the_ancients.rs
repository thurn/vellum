// Generated from the card store by `just card header`: notes go below the end marker.
//! Invoke the Ancients {1}{G}{G}{G}{G}
//! Sorcery
//!
//! Create two 4/5 green Spirit creature tokens. For each of them, put your choice of a reach
//! counter, a vigilance counter, or a trample counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenG45.card();

pub static CARD: CardDef = Printed::InvokeTheAncients
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &SPIRIT, 2),
        for_each_object(
            those(),
            &add_counter_of_choice(
                Objects::Each,
                &[
                    CounterKind::Reach,
                    CounterKind::Vigilance,
                    CounterKind::Trample,
                ],
            ),
        ),
    ]))])
    .card()
    .creating(&[&SPIRIT]);
