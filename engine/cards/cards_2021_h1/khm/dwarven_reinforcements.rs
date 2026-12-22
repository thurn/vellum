// Generated from the card store by `just card header`: notes go below the end marker.
//! Dwarven Reinforcements {3}{R}
//! Sorcery
//!
//! Create two 2/1 red Dwarf Berserker creature tokens.
//! Foretell {1}{R} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft 8df606f6c7af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Dwarven Reinforcements
static DWARF_BERSERKER: CardDef = Token::DwarfBerserkerToken.card();

pub static CARD: CardDef = Printed::DwarvenReinforcements
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &DWARF_BERSERKER, 2)),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{1}{R}"))])
    .card()
    .creating(&[&DWARF_BERSERKER]);
