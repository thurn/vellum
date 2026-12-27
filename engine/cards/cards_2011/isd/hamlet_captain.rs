// Generated from the card store by `just card header`: notes go below the end marker.
//! Hamlet Captain {1}{G}
//! Creature — Human Warrior, 2/2
//!
//! Whenever this creature attacks or blocks, other Humans you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    Objects::Other(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Human),
        Filter::Whose(&Players::You),
    ]))),
    &[Modification::ModifyPt(1, 1)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::HamletCaptain
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
