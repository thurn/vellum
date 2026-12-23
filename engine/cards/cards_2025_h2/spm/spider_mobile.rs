// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Mobile {3}
//! Artifact — Vehicle, 3/3
//!
//! Trample
//! Whenever this Vehicle attacks or blocks, it gets +1/+1 until end of turn for each Spider you
//! control.
//! Crew 2
// End of the generated card header.
// Provisional (proof, oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    this(),
    &[Modification::plus_pt_by(
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Spider),
            Filter::Whose(&Players::You),
        ]))),
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Spider),
            Filter::Whose(&Players::You),
        ]))),
    )],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::SpiderMobile
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::crew(2),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
