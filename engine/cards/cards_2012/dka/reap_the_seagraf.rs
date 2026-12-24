// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap the Seagraf {2}{B}
//! Sorcery
//!
//! Create a 2/2 black Zombie creature token.
//! Flashback {4}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread d93359b74470, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Reap the Seagraf
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::ReapTheSeagraf
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &ZOMBIE, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{U}"),
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE]);
