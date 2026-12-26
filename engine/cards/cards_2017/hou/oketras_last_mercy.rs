// Generated from the card store by `just card header`: notes go below the end marker.
//! Oketra's Last Mercy {1}{W}{W}
//! Sorcery
//!
//! Your life total becomes equal to your starting life total. Lands you control don't untap during
//! your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OketrasLastMercy
    .abilities(&[Ability::spell().effect(&sequence(&[
        set_life(you(), Amount::StartingLife(Players::You)),
        Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
            you(),
            Types::LAND,
        ))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
