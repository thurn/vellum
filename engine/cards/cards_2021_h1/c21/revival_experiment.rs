// Generated from the card store by `just card header`: notes go below the end marker.
//! Revival Experiment {4}{B}{G}
//! Sorcery
//!
//! For each permanent type, return up to one card of that type from your graveyard to the
//! battlefield. You lose 3 life for each card returned this way. Exile Revival Experiment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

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

    const REVIVAL: &str = Card::RevivalExperiment;
    const SIMULACRUM: &str = Card::SolemnSimulacrum;
    const LANDS: &[&str] = &[
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Revival Experiment returns a card of two types once")
                .interaction(&[Card::SolemnSimulacrum])
                .battlefield(P0, LANDS)
                .graveyard(P0, &[SIMULACRUM])
                .hand(P0, &[REVIVAL])
                .actions(&[
                    ME.casts(REVIVAL),
                    Resolve,
                    ME.picks_up_to(SIMULACRUM),
                    ME.has(Zone::Battlefield, SIMULACRUM, 1),
                    ME.has(Zone::Exile, REVIVAL, 1),
                    ME.life(17),
                ]),
        ];
}
