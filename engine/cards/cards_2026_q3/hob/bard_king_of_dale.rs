// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard, King of Dale {4}{W}{U}
//! Legendary Creature — Human Noble Archer, 3/5
//!
//! Reach, vigilance
//! If you would draw a card except the first one you draw in each of your draw steps, draw two
//! cards instead.
//! If one or more tokens would be created under your control, twice that many of those tokens are
//! created instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BardKingOfDale
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::replacing(&Replacement::draws_except_first_in_draw_step(Players::You))
            .effect(&draw(you(), 2)),
        Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        )),
    ])
    .card();
