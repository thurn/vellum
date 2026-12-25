// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Revelation {2}{G}
//! Sorcery
//!
//! Reveal the top six cards of your library. You may put any number of snow permanent cards from
//! among them into your hand. Put the rest into your graveyard.
// End of the generated card header.
// Provisional (unread c441a4fdb575, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialRevelation
    .abilities(&[Ability::spell().effect(&Effect::Dig {
        player: you(),
        library: None,
        look: Amount::Fixed(6),
        take: Taken::ChooseRevealed(&Choose {
            count: u8::MAX,
            up_to: true,
            filter: Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Supertypes(Supertypes::SNOW),
            ]),
            to: PutTo::Hand { reveal: false },
            different: None,
        }),
        top: 0,
        top_optional: false,
        rest: LibraryRest::Graveyard,
    })])
    .card();
