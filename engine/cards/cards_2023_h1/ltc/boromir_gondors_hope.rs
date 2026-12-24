// Generated from the card store by `just card header`: notes go below the end marker.
//! Boromir, Gondor's Hope {2}{W}{U}
//! Legendary Creature — Human Warrior, 3/4
//!
//! Whenever Boromir enters or attacks, look at the top six cards of your library. You may reveal a
//! Human or artifact card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread a7cd508e18b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = dig(
    you(),
    6,
    Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
        Filter::Subtype(Subtype::Human),
        Filter::Types(Types::ARTIFACT),
    ]))),
    LibraryOrder::Random,
);

pub static CARD: CardDef = Printed::BoromirGondorsHope
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
    ])
    .card();
