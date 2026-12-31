// Generated from the card store by `just card header`: notes go below the end marker.
//! Deep Spawn {5}{U}{U}{U}
//! Creature — Homarid, 6/6
//!
//! Trample
//! At the beginning of your upkeep, sacrifice this creature unless you mill two cards.
//! {U}: This creature gains shroud until end of turn and doesn't untap during your next untap step.
//! Tap this creature. (A creature with shroud can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeepSpawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::Mill(2)),
        )),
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
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
