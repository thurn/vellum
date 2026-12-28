// Generated from the card store by `just card header`: notes go below the end marker.
//! Muse Vessel {4}
//! Artifact
//!
//! {3}, {T}: Target player exiles a card from their hand. Activate only as a sorcery.
//! {1}: Choose a card exiled with this artifact. You may play that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PickLimit;

pub static CARD: CardDef = Printed::MuseVessel
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::ChooseCards {
                    player: target_player(),
                    among: cards_in(Zone::Hand, &target_player(), Filter::Any),
                    count: Amount::Fixed(1),
                    limit: PickLimit::Exactly,
                    prompt: Prompt::new(Purpose::Choose),
                },
                exile_linked(those()),
            ])),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&sequence(&[
            choose(
                you(),
                exiled_with_this(),
                Prompt::new(Purpose::Choose).most(1),
            ),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
