// Generated from the card store by `just card header`: notes go below the end marker.
//! Master Piandao {4}{W}
//! Legendary Creature — Human Warrior Ally, 4/4
//!
//! First strike
//! Whenever Master Piandao attacks, look at the top four cards of your library. You may reveal an
//! Ally, Equipment, or Lesson card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterPiandao
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[whenever_attacks(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Ally),
            Filter::Subtype(Subtype::Equipment),
            Filter::Subtype(Subtype::Lesson),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
