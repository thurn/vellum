// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightspear Zealot {2}{W}
//! Creature — Human Soldier, 2/4
//!
//! Vigilance
//! This creature gets +2/+0 as long as you've cast two or more spells this turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const TWO_SPELLS: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::BrightspearZealot
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(TWO_SPELLS),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
