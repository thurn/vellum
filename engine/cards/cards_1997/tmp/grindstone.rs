// Generated from the card store by `just card header`: notes go below the end marker.
//! Grindstone {1}
//! Artifact
//!
//! {3}, {T}: Target player mills two cards. If two cards that share a color were milled this way,
//! repeat this process.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REPEAT_CONDITION: Condition = Condition::ShareColor(Objects::Milled);

static MILL_AND_REPEAT: Effect = Effect::Repeat {
    player: you(),
    body: &mill(target_player(), 2),
    stop: Stop::Unless(&REPEAT_CONDITION),
};

pub static CARD: CardDef = Printed::Grindstone
    .abilities(&[
        Ability::activated(Cost::of(ManaCost::generic(3), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&MILL_AND_REPEAT),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
