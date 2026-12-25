// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Ageless Insight {2}{U}{U}
//! Legendary Enchantment
//!
//! If you would draw a card except the first one you draw in each of your draw steps, draw two
//! cards instead.
// End of the generated card header.
// Provisional (unread 5c1e9db747a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisAgelessInsight
    .abilities(&[
        Ability::replacing(&Replacement::draws_except_first_in_draw_step(Players::You))
            .effect(&draw(you(), 2)),
    ])
    .card();
