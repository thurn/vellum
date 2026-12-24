// Generated from the card store by `just card header`: notes go below the end marker.
//! Lab Rats {B}
//! Sorcery
//!
//! Buyback {4} (You may pay an additional {4} as you cast this spell. If you do, put this card into
//! your hand as it resolves.)
//! Create a 1/1 black Rat creature token.
// End of the generated card header.
// Provisional (unread 00012bbb2e92, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lab Rats
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::LabRats
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &RAT, 1))])
    .casting(&[CastingOption::Buyback(mana("{4}"))])
    .card()
    .creating(&[&RAT]);
