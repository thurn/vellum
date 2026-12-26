// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverflame Ritual {3}{W}
//! Sorcery
//!
//! Put a +1/+1 counter on each creature you control.
//! Adamant — If at least three white mana was spent to cast this spell, creatures you control gain
//! vigilance until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverflameRitual
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            CounterKind::PlusOne,
            1,
        ),
        if_then(
            Condition::SpentMana(mana("{W}{W}{W}")),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
