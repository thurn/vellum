// Generated from the card store by `just card header`: notes go below the end marker.
//! Wojek Siren {W}
//! Instant
//!
//! Radiance — Target creature and each other creature that shares a color with it get +1/+1 until
//! end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::WojekSiren
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            RADIANCE,
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
