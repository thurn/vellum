// Generated from the card store by `just card header`: notes go below the end marker.
//! Rally the Righteous {1}{R}{W}
//! Instant
//!
//! Radiance — Untap target creature and each other creature that shares a color with it. Those
//! creatures get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::RallyTheRighteous
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Untap(RADIANCE),
            modify(
                those(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
