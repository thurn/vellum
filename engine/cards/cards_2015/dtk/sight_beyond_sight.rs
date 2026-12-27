// Generated from the card store by `just card header`: notes go below the end marker.
//! Sight Beyond Sight {3}{U}
//! Sorcery
//!
//! Look at the top two cards of your library. Put one of them into your hand and the other on the
//! bottom of your library.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SightBeyondSight
    .abilities(&[
        Ability::spell().effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(2),
            take: taken_into_hand(1),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::rebound(),
    ])
    .card();
