// Generated from the card store by `just card header`: notes go below the end marker.
//! Cyclopean Snare {2}
//! Artifact
//!
//! {3}, {T}: Tap target creature, then return this artifact to its owner's hand.
// End of the generated card header.
// Provisional (unread 275bfcea33a3, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CyclopeanSnare
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[Effect::Tap(target()), return_to_hand(this())]))],
    )
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card();
