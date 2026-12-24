// Generated from the card store by `just card header`: notes go below the end marker.
//! Call of the Herd {2}{G}
//! Sorcery
//!
//! Create a 3/3 green Elephant creature token.
//! Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 1c71d8ad33f7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Call of the Herd
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::CallOfTheHerd
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEPHANT, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ELEPHANT]);
