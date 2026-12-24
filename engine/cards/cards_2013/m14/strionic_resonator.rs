// Generated from the card store by `just card header`: notes go below the end marker.
//! Strionic Resonator {2}
//! Artifact
//!
//! {2}, {T}: Copy target triggered ability you control. You may choose new targets for the copy. (A
//! triggered ability uses the words "when," "whenever," or "at.")
// End of the generated card header.
// Provisional (unread 4e099e5dfec5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrionicResonator
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::TriggeredAbility,
                Filter::Whose(&Players::You),
            ))
            .effect(&copy_spell(target()))],
    )
    .card();
