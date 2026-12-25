// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Reliquary {2}{W}
//! Artifact
//!
//! {T}: Return another target permanent you control and all Auras you control attached to it to
//! their owner's hand. Activate only during your turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Another target permanent you control and all Auras you control attached to it".
const IT_AND_ITS_AURAS: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        yours(),
        Filter::AttachedTo(&target()),
    ])),
);

pub static CARD: CardDef = Printed::EssenceReliquary
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(yours()).other())
        .effect(&return_to_hand(IT_AND_ITS_AURAS))
        .during_your_turn()])
    .card();
