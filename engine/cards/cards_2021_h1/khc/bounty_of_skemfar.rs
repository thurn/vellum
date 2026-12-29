// Generated from the card store by `just card header`: notes go below the end marker.
//! Bounty of Skemfar {2}{G}
//! Sorcery
//!
//! Reveal the top six cards of your library. You may put up to one land card from among them onto
//! the battlefield tapped and up to one Elf card from among them into your hand. Put the rest on
//! the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BountyOfSkemfar
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(6),
        take: Taken::ChooseThenRevealed(
            &Choose {
                count: 1,
                up_to: true,
                filter: land(),
                to: PutTo::Battlefield { tapped: true },
                different: None,
            },
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::Subtype(Subtype::Elf),
                to: PutTo::Hand { reveal: false },
                different: None,
            },
        ),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Bottom(LibraryOrder::Random),
    })])
    .card();
