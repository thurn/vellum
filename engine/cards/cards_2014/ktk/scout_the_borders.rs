// Generated from the card store by `just card header`: notes go below the end marker.
//! Scout the Borders {2}{G}
//! Sorcery
//!
//! Reveal the top five cards of your library. You may put a creature or land card from among them
//! into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (unread aa52cf96c03d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScoutTheBorders
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(5),
        take: Taken::ChooseRevealed(&Choose {
            count: 1,
            up_to: true,
            filter: Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
