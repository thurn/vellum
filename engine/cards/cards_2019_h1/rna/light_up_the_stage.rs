// Generated from the card store by `just card header`: notes go below the end marker.
//! Light Up the Stage {2}{R}
//! Sorcery
//!
//! Spectacle {R} (You may cast this spell for its spectacle cost rather than its mana cost if an
//! opponent lost life this turn.)
//! Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
// End of the generated card header.
// Provisional (unread 664ba5a7b266, rulings, ui): `just set debt` says what is left to settle.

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
