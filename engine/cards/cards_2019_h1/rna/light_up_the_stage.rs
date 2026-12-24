// Generated from the card store by `just card header`: notes go below the end marker.
//! Light Up the Stage {2}{R}
//! Sorcery
//!
//! Spectacle {R} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Phase draft 664ba5a7b266: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightUpTheStage
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(top_of_library(&you(), 2)),
        permit_cast(
            you(),
            those(),
            Duration::EndOfYourNextTurn,
            CastTerms::PLAIN.played(),
        ),
    ]))])
    .casting(&[CastingOption::keyed(CostKeyword::Spectacle, mana("{R}"))])
    .card();
