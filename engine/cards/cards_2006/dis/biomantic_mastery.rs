// Generated from the card store by `just card header`: notes go below the end marker.
//! Biomantic Mastery {4}{G/U}{G/U}{G/U}
//! Sorcery
//!
//! Draw a card for each creature target player controls, then draw a card for each creature another
//! target player controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const FIRST: Amount = Amount::Count(&permanents_controlled_by(
    &Players::Target(SpecIx::new(0)),
    creature(),
));
const SECOND: Amount = Amount::Count(&permanents_controlled_by(
    &Players::Target(SpecIx::new(1)),
    creature(),
));

pub static CARD: CardDef = Printed::BiomanticMastery
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::player(), TargetSpec::player().distinct()])
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: FIRST,
            },
            Effect::Draw {
                player: you(),
                count: SECOND,
            },
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
