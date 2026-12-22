// Generated from the card store by `just card header`: notes go below the end marker.
//! Warped Researcher {4}{U}
//! Creature — Human Wizard Mutant, 3/4
//!
//! Whenever a player cycles a card, this creature gains flying and shroud until end of turn. (It
//! can't be the target of spells or abilities.)
// End of the generated card header.
// Phase draft 3a2325d953d8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarpedResearcher
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&modify(
        this(),
        &[Modification::AddKeywords(
            Keywords::FLYING.union(Keywords::SHROUD),
        )],
        Duration::EndOfTurn,
    ))])
    .card();
