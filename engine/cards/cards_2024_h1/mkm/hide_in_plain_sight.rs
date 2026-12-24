// Generated from the card store by `just card header`: notes go below the end marker.
//! Hide in Plain Sight {3}{G}
//! Sorcery
//!
//! Look at the top five cards of your library, cloak two of them, and put the rest on the bottom of
//! your library in a random order. (To cloak a card, put it onto the battlefield face down as a 2/2
//! creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HideInPlainSight
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&Choose {
            count: 2,
            up_to: false,
            filter: Filter::Any,
            to: PutTo::BattlefieldFaceDown(FaceDownWay::Cloak),
            different: None,
        }),
        LibraryOrder::Random,
    ))])
    .card();
