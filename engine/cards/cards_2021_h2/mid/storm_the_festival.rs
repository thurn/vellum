// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm the Festival {3}{G}{G}{G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may put up to two permanent cards with mana
//! value 5 or less from among them onto the battlefield. Put the rest on the bottom of your library
//! in a random order.
//! Flashback {7}{G}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormTheFestival
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        5,
        &Choose {
            count: 2,
            up_to: true,
            filter: Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most(5)]),
            to: PutTo::Battlefield { tapped: false },
            different: None,
        },
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{7}{G}{G}{G}"),
        parts: &[],
    }])
    .card();
