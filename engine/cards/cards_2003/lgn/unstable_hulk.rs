// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Hulk {1}{R}{R}
//! Creature — Goblin Mutant, 2/2
//!
//! Morph {3}{R}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, it gets +6/+6 and gains trample until end of turn. You
//! skip your next turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::UnstableHulk
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::ModifyPt(6, 6),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::Keyword(&SKIP_TURN),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{R}{R}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
