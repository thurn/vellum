// Generated from the card store by `just card header`: notes go below the end marker.
//! Lair Delve {2}{G}
//! Sorcery
//!
//! Reveal the top two cards of your library. Put all creature and land cards revealed this way into
//! your hand and the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LairDelve
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(2),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: false,
            filter: Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Any),
    })])
    .card();
