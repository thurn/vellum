// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Warrior {4}{U}
//! Creature — Homarid Warrior, 3/3
//!
//! {U}: This creature gains shroud until end of turn and doesn't untap during your next untap step.
//! Tap it. (A creature with shroud can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HomaridWarrior
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::SHROUD)],
                Duration::EndOfTurn,
            ),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntapOf {
                objects: this(),
                player: you(),
            })),
            Effect::Tap(this()),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::AndShared, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
