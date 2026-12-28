// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Estates {1}{W}
//! Sorcery
//!
//! If an opponent controls more lands than you, search your library for up to three Plains cards,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));
pub static CARD: CardDef = Printed::GiftOfEstates
    .abilities(&[Ability::spell().effect(&if_then(
        Condition::Compare(
            Amount::Most(Players::EachOpponent, &YOUR_LANDS),
            Comparison::MoreThan,
            YOUR_LANDS,
        ),
        &Effect::Search {
            player: Players::You,
            filter: Filter::Subtype(Subtype::Plains),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        },
    ))])
    .card();
