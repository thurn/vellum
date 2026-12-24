// Generated from the card store by `just card header`: notes go below the end marker.
//! Herd Baloth {3}{G}{G}
//! Creature — Beast, 4/4
//!
//! Whenever one or more +1/+1 counters are put on this creature, you may create a 4/4 green Beast
//! creature token.
// End of the generated card header.
// Provisional (unread 806e4337ac5b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Herd Baloth
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::HerdBaloth
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(Some(CounterKind::PlusOne), vellum_card::Subject::This).batched()
        },
    )
    .effect(&may(you(), &create_tokens(you(), &BEAST, 1)))])
    .card()
    .creating(&[&BEAST]);
