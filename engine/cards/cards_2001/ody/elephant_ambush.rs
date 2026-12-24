// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Ambush {2}{G}{G}
//! Instant
//!
//! Create a 3/3 green Elephant creature token.
//! Flashback {6}{G}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread 57663784434f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elephant Ambush
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::ElephantAmbush
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEPHANT, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{G}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ELEPHANT]);
