// Generated from the card store by `just card header`: notes go below the end marker.
//! Struggle for Sanity {2}{B}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. That player exiles a card from it, then you exile a card
//! from it. Repeat this process until all cards in that hand have been exiled. That player returns
//! the cards they exiled this way to their hand and puts the rest into their graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StruggleForSanity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::Choice(ChoiceEffect::AlternateExileFromHand {
            player: target_player(),
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRUGGLE: &str = Card::StruggleForSanity;
    const LANDS: &[&str] = &[Card::Swamp; 4];

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Struggle for Sanity splits the hand between the two players' exiles")
                .battlefield(P0, LANDS)
                .hand(P0, &[STRUGGLE])
                .hand(P1, &[Prop::Instant, Prop::Artifact, Prop::Vanilla])
                .actions(&[
                    ME.casts(STRUGGLE),
                    Resolve,
                    THEM.picks(Prop::Instant),
                    ME.picks(Prop::Artifact),
                    THEM.has(Zone::Hand, Prop::Instant, 1),
                    THEM.has(Zone::Hand, Prop::Vanilla, 1),
                    THEM.has(Zone::Graveyard, Prop::Artifact, 1),
                ]),
        ];
}
