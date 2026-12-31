// Generated from the card store by `just card header`: notes go below the end marker.
//! Avizoa {3}{U}
//! Creature — Jellyfish, 2/2
//!
//! Flying
//! {0}: This creature gets +2/+2 until end of turn. You skip your next untap step. Activate only
//! once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_UNTAP: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipUntapStep(you()));

pub static CARD: CardDef = Printed::Avizoa
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{0}")))
        .effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            Effect::Keyword(&SKIP_UNTAP),
        ]))
        .once_each_turn()])
    .wordings(&[Wording::of(0).says_you()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
