// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexplained Vision {4}{U}
//! Sorcery
//!
//! Draw three cards.
//! Adamant — If at least three blue mana was spent to cast this spell, scry 3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexplainedVision
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 3),
        if_then(Condition::SpentMana(mana("{U}{U}{U}")), &scry(you(), 3)),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
