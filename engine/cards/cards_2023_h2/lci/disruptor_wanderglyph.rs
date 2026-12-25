// Generated from the card store by `just card header`: notes go below the end marker.
//! Disruptor Wanderglyph {4}
//! Artifact Creature — Golem, 3/4
//!
//! Whenever this creature attacks, exile target card from an opponent's graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DisruptorWanderglyph
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Owned(&Players::EachOpponent),
        ))
        .effect(&exile(target()))])
    .card();
