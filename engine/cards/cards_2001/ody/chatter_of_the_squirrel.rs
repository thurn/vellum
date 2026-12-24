// Generated from the card store by `just card header`: notes go below the end marker.
//! Chatter of the Squirrel {G}
//! Sorcery
//!
//! Create a 1/1 green Squirrel creature token.
//! Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 8d187ef1bfae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chatter of the Squirrel
static SQUIRREL: CardDef = Token::SquirrelToken.card();

pub static CARD: CardDef = Printed::ChatterOfTheSquirrel
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &SQUIRREL, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&SQUIRREL]);
