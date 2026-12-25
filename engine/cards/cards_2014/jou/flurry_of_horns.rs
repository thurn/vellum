// Generated from the card store by `just card header`: notes go below the end marker.
//! Flurry of Horns {4}{R}
//! Sorcery
//!
//! Create two 2/3 red Minotaur creature tokens with haste.
// End of the generated card header.
// Provisional (unread 78f7fc3d1ee5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Flurry of Horns
static MINOTAUR: CardDef = Token::MinotaurToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::FlurryOfHorns
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &MINOTAUR, 2))])
    .card()
    .creating(&[&MINOTAUR]);
