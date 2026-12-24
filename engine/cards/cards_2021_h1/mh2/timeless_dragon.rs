// Generated from the card store by `just card header`: notes go below the end marker.
//! Timeless Dragon {3}{W}{W}
//! Creature — Dragon, 5/5
//!
//! Flying
//! Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put
//! it into your hand, then shuffle.)
//! Eternalize {2}{W}{W} ({2}{W}{W}, Exile this card from your graveyard: Create a token that's a
//! copy of it, except it's a 4/4 black Zombie Dragon with no mana cost. Eternalize only as a
//! sorcery.)
// End of the generated card header.
// Provisional (unread fcb8c3fe60e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimelessDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::eternalize(mana("{2}{W}{W}"), 0),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        ),
    ])
    .excepts(&[ETERNALIZED])
    .card();
