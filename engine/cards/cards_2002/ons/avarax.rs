// Generated from the card store by `just card header`: notes go below the end marker.
//! Avarax {3}{R}{R}
//! Creature — Beast, 3/3
//!
//! Haste
//! When this creature enters, you may search your library for a card named Avarax, reveal it, put
//! it into your hand, then shuffle.
//! {1}{R}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 67f369b9d551, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Avarax
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(you(), Filter::Named("Avarax"), Found::RevealToHand),
        )),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
