// Generated from the card store by `just card header`: notes go below the end marker.
//! Tracker's Instincts {1}{G}
//! Sorcery
//!
//! Reveal the top four cards of your library. Put a creature card from among them into your hand
//! and the rest into your graveyard.
//! Flashback {2}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrackersInstincts
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(4),
        take: Taken::ChooseRevealed(&Choose {
            count: 1,
            up_to: false,
            filter: Filter::Types(Types::CREATURE),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{2}{U}"),
        parts: &[],
    }])
    .card();
