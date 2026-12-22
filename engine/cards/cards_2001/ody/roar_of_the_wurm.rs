// Generated from the card store by `just card header`: notes go below the end marker.
//! Roar of the Wurm {6}{G}
//! Sorcery
//!
//! Create a 6/6 green Wurm creature token.
//! Flashback {3}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Phase draft 1f08f9049170: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Roar of the Wurm
static WURM: CardDef = Token::WurmTokenG.card();

pub static CARD: CardDef = Printed::RoarOfTheWurm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WURM, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&WURM]);
