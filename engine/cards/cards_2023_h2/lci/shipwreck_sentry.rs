// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipwreck Sentry {1}{U}
//! Creature — Human Pirate, 3/3
//!
//! Defender
//! As long as an artifact entered the battlefield under your control this turn, this creature can
//! attack as though it didn't have defender.
// End of the generated card header.
// Provisional (unread d50ed3f75011, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipwreckSentry
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
