// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrust the Spark {3}{G}{U}
//! Sorcery
//!
//! You may sacrifice a planeswalker. If you do, search your library for a planeswalker card, put it
//! onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (unread cb814dc6cda8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntrustTheSpark
    .abilities(&[Ability::spell().effect(&sequence(&[
        may(
            you(),
            &sacrifice_chosen(you(), Filter::Types(Types::PLANESWALKER), 1),
        ),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::Types(Types::PLANESWALKER),
                Found::OntoBattlefield,
            ),
        ),
    ]))])
    .card();
