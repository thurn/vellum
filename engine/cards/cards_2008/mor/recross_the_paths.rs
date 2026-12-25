// Generated from the card store by `just card header`: notes go below the end marker.
//! Recross the Paths {2}{G}
//! Sorcery
//!
//! Reveal cards from the top of your library until you reveal a land card. Put that card onto the
//! battlefield and the rest on the bottom of your library in any order. Clash with an opponent. If
//! you win, return Recross the Paths to its owner's hand. (Each clashing player reveals the top
//! card of their library, then puts that card on their choice of the top or bottom. A player wins
//! if their card had a greater mana value.)
// End of the generated card header.
// Provisional (unread 6da24179b2c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RecrossThePaths
    .abilities(&[Ability::spell().effect(&sequence(&[
        reveal_until_then(
            you(),
            Filter::Types(Types::LAND),
            &Revealed {
                found: PutTo::Battlefield { tapped: false },
                rest: LibraryRest::Bottom(LibraryOrder::Any),
                matches: 1,
            },
        ),
        clash_with_an_opponent(),
        if_then(if_you_win_the_clash(), &return_to_hand(this())),
    ]))])
    .card();
