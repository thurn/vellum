// Generated from the card store by `just card header`: notes go below the end marker.
//! Bestial Incursion {3}{G}
//! Sorcery
//!
//! Create a 4/4 green Beast creature token with trample.
//! Flashback {5}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 877d67cdbb45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bestial Incursion
static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::BestialIncursion
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BEAST, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BEAST]);
