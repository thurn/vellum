// Generated from the card store by `just card header`: notes go below the end marker.
//! Memory Deluge {2}{U}{U}
//! Instant
//!
//! Look at the top X cards of your library, where X is the amount of mana spent to cast this spell.
//! Put two of them into your hand and the rest on the bottom of your library in a random order.
//! Flashback {5}{U}{U} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MemoryDeluge
    .abilities(&[Ability::spell().where_x().effect(&dig_looking(
        you(),
        Amount::Paid(PaidAmount::ManaSpent(Objects::This)),
        taken_into_hand(2),
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}{U}"),
        parts: &[],
    }])
    .card();
