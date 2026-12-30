// Generated from the card store by `just card header`: notes go below the end marker.
//! Revival Experiment {4}{B}{G}
//! Sorcery
//!
//! For each permanent type, return up to one card of that type from your graveyard to the
//! battlefield. You lose 3 life for each card returned this way. Exile Revival Experiment.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevivalExperiment
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::ReturnByPermanentType { player: you() }),
        Effect::LoseLife {
            player: you(),
            amount: Amount::Times(3, &Amount::ThatMany),
        },
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
