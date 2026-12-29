// Generated from the card store by `just card header`: notes go below the end marker.
//! Victor Mancha, Runaway {5}
//! Legendary Artifact Creature — Human Hero, 4/4
//!
//! When Victor Mancha enters, exile target card from your graveyard. You may play it for as long as
//! you control Victor Mancha.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VictorManchaRunaway
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Whose(&Players::You),
        ))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::WhileSource(SourceBound::YOU_CONTROL),
                CastTerms::PLAIN.played(),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MANCHA: &str = Card::VictorManchaRunaway;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Victor Mancha: exiled card can be played while you control him")
        .interaction(&[Card::LightningBolt])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[MANCHA])
        .graveyard(P0, &[Card::LightningBolt])
        .actions(&[
            ME.casts(MANCHA),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, Card::LightningBolt, 1),
            ME.casts(Card::LightningBolt),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ])];
}
