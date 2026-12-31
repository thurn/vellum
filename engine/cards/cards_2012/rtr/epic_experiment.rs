// Generated from the card store by `just card header`: notes go below the end marker.
//! Epic Experiment {X}{U}{R}
//! Sorcery
//!
//! Exile the top X cards of your library. You may cast instant and sorcery spells with mana value X
//! or less from among them without paying their mana costs. Then put all cards exiled this way that
//! weren't cast into your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpicExperiment
    .abilities(&[Ability::spell().effect(&Effect::Sequence(&[
        exile(top_of_library_amount(&Players::You, &Amount::X)),
        Effect::MayCast {
            player: you(),
            card: Objects::Those,
            terms: &const { CastTerms::FREE.spells(const { &instant_or_sorcery() }) },
            free_below: Some(Amount::Plus(1, &Amount::X)),
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: true,
            instead: None,
        },
        put_into_graveyard(Objects::ExiledThisWay),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXPERIMENT: &str = Card::EpicExperiment;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Epic Experiment puts the cards it exiled and did not cast into your graveyard",
    )
    .interaction(&[BOLT])
    .hand(P0, &[EXPERIMENT])
    .battlefield(
        P0,
        &[Card::Island, Card::Island, Card::Mountain, Card::Mountain],
    )
    .library(P0, &[BOLT, Card::Forest])
    .actions(&[
        ME.casts(EXPERIMENT),
        ME.x(2),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Graveyard, BOLT, 1),
        ME.has(Zone::Graveyard, Card::Forest, 1),
        ME.has_cards(Zone::Exile, 0),
    ])];
}
