// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Wickerfolk {R}{G}
//! Artifact Creature — Scarecrow, 3/2
//!
//! Haste
//! Delirium — This creature gets +1/+1 and has trample as long as there are four or more card types
//! among cards in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DELIRIUM: Condition = Condition::Compare(
    Amount::CardTypesAmong(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::WildfireWickerfolk
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(DELIRIUM),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
