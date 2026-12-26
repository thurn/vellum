// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Gargaroth {3}{G}{G}
//! Creature — Beast, 6/6
//!
//! Reach, vigilance, trample
//! Whenever this creature attacks or blocks, choose one —
//! • Create a 3/3 green Beast creature token.
//! • You gain 3 life.
//! • Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.card();

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &BEAST, 1), &[]),
    Mode::new(&gain_life(you(), 3), &[]),
    Mode::new(&draw(you(), 1), &[]),
]);

pub static CARD: CardDef = Printed::ElderGargaroth
    .keywords(
        Keywords::REACH
            .union(Keywords::TRAMPLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&const { Trigger::ATTACKS.also(&Trigger::BLOCKS) }).choosing(&MODAL),
    ])
    .card()
    .creating(&[&BEAST]);
