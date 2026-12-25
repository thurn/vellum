// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with the Gods {1}{G}
//! Sorcery
//!
//! Reveal the top five cards of your library. You may put a creature or enchantment card from among
//! them into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (unread f77480e34868, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithTheGods
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::ChooseRevealed(&Choose {
            count: 1,
            up_to: true,
            filter: Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
