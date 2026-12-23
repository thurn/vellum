// Generated from the card store by `just card header`: notes go below the end marker.
//! Thwip! {W}
//! Instant
//!
//! Target creature gets +2/+2 and gains flying until end of turn. If it's a Spider, you gain 2
//! life.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Thwip
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::FLYING),
                ],
                Duration::EndOfTurn,
            ),
            if_then(
                Condition::Is(target(), Filter::Subtype(Subtype::Spider)),
                &gain_life(you(), 2),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
