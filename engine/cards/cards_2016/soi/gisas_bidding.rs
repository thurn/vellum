// Generated from the card store by `just card header`: notes go below the end marker.
//! Gisa's Bidding {2}{B}{B}
//! Sorcery
//!
//! Create two 2/2 black Zombie creature tokens.
//! Madness {2}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Phase draft 323b1725029d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Gisa's Bidding
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::GisasBidding
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ZOMBIE, 2)),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{2}{B}"))])
    .card()
    .creating(&[&ZOMBIE]);
