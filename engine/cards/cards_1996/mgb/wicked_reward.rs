// Generated from the card store by `just card header`: notes go below the end marker.
//! Wicked Reward {1}{B}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Target creature gets +4/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WickedReward
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
