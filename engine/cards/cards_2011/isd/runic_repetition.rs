// Generated from the card store by `just card header`: notes go below the end marker.
//! Runic Repetition {2}{U}
//! Sorcery
//!
//! Return target exiled card with flashback you own to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunicRepetition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::ExiledCard,
            Filter::All(&[Filter::HasFlashback, Filter::Owned(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Runic Repetition returns a flashback card from exile")
        .interaction(&[Card::ThinkTwice])
        .hand(P0, &[Card::RunicRepetition])
        .graveyard(P0, &[Card::ThinkTwice])
        .library(P0, &[Card::Island, Card::Island])
        .battlefield(P0, &[Card::Island; 6])
        .actions(&[
            Action::Cast {
                player: P0,
                card: Card::ThinkTwice,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.casts(Card::RunicRepetition),
            Resolve,
            ME.has(Zone::Hand, Card::ThinkTwice, 1),
        ])];
}
