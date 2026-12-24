// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbol of Unsummoning {2}{U}
//! Sorcery
//!
//! Return target creature to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 15e20d9a3bde, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SymbolOfUnsummoning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
