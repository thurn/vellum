// Generated from the card store by `just card header`: notes go below the end marker.
//! Pull from Eternity {W}
//! Instant
//!
//! Put target face-up exiled card into its owner's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PullFromEternity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exiled_card(Filter::Not(&Filter::FaceDown)))
        .effect(&put_into_graveyard(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Pull from Eternity returns an exiled card to its owner's graveyard")
        .hand(P0, &[Card::PullFromEternity])
        .battlefield(P0, &[Card::Plains])
        .exile(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(Card::PullFromEternity),
            Resolve,
            THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
        ])];
}
