// Generated from the card store by `just card header`: notes go below the end marker.
//! Gert and Old Lace, Runaways {2}{R/G}
//! Legendary Creature — Human Dinosaur Hero, 4/3
//!
//! Trample (This creature can deal excess combat damage to the player they're attacking.)
//! When Gert and Old Lace enter, you may discard a card. If you do, search your library for a basic
//! land card, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GertAndOldLaceRunaways
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        may(you(), &discard(you(), 1)),
        if_then(
            Condition::Did,
            &search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
                Found::RevealToHand,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
