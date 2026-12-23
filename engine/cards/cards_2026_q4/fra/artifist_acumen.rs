// Generated from the card store by `just card header`: notes go below the end marker.
//! Artifist Acumen {R}
//! Sorcery
//!
//! Creatures you control gain first strike until end of turn.
//! Draw a card.
// End of the generated card header.
// Phase draft d8f1d6e13f40: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtifistAcumen
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ),
        draw(you(), 1),
    ]))])
    .card();
