// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul-Guide Lantern {1}
//! Artifact
//!
//! When this artifact enters, exile target card from a graveyard.
//! {T}, Sacrifice this artifact: Exile each opponent's graveyard.
//! {1}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulGuideLantern
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::activated(tap_and_sacrifice())
            .effect(&exile(graveyard_of(&Players::EachOpponent))),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
