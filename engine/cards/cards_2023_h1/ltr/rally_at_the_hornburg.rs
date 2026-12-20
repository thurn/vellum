// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally at the Hornburg {1}{R}
//! Sorcery
//!
//! Create two 1/1 white Human Soldier creature tokens. Humans you control gain haste until end of
//! turn.
// End of the generated card header.
// Phase draft 43a87b6a6731: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Rally at the Hornburg
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::RallyAtTheHornburg
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &HUMAN_SOLDIER, 2),
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ])),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
