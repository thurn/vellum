// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidal Courier {3}{U}
//! Creature — Merfolk, 1/2
//!
//! When this creature enters, reveal the top four cards of your library. Put all Merfolk cards
//! revealed this way into your hand and the rest on the bottom of your library in any order.
//! {3}{U}: This creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread 64bda996f212, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidalCourier
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Subtype(Subtype::Merfolk),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Any),
        }),
        Ability::activated(Cost::mana(mana("{3}{U}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
