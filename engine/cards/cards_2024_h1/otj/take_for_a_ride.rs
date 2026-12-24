// Generated from the card store by `just card header`: notes go below the end marker.
//! Take for a Ride {2}{R}
//! Sorcery
//!
//! Take for a Ride has flash as long as you've committed a crime this turn. (Targeting opponents,
//! anything they control, and/or cards in their graveyards is a crime.)
//! Gain control of target creature until end of turn. Untap that creature. It gains haste until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You've committed a crime this turn".
static COMMITTED_A_CRIME: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::Crimes, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TakeForARide
    .flash_if(&COMMITTED_A_CRIME)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
