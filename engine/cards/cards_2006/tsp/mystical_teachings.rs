// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystical Teachings {3}{U}
//! Instant
//!
//! Search your library for an instant card or a card with flash, reveal it, put it into your hand,
//! then shuffle.
//! Flashback {5}{B} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticalTeachings
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Keywords(Keywords::FLASH),
        ]),
        Found::RevealToHand,
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}"),
        parts: &[],
    }])
    .card();
