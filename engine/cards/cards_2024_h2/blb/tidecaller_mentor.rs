// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidecaller Mentor {1}{U}{B}
//! Creature — Rat Wizard, 3/3
//!
//! Menace
//! Threshold — When this creature enters, if there are seven or more cards in your graveyard,
//! return up to one target nonland permanent to its owner's hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::TidecallerMentor
    .keywords(Keywords::MENACE)
    .abilities(&[when_enters(&return_to_hand(target()))
        .only_if(&THRESHOLD)
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, nonland()))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
