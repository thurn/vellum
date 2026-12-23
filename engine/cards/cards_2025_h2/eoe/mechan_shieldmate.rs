// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechan Shieldmate {1}{U}
//! Artifact Creature — Robot Soldier, 3/2
//!
//! Defender
//! As long as an artifact entered the battlefield under your control this turn, this creature can
//! attack as though it didn't have defender.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MechanShieldmate
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();
