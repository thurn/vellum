// Generated from the card store by `just card header`: notes go below the end marker.
//! Outmuscle {3}{G}
//! Sorcery
//!
//! Put a +1/+1 counter on target creature you control, then it fights target creature you don't
//! control. (Each deals damage equal to its power to the other.)
//! Adamant — If at least three green mana was spent to cast this spell, the creature you control
//! gains indestructible until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outmuscle
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            fight(nth_target(0), nth_target(1)),
            if_then(
                Condition::SpentMana(mana("{G}{G}{G}")),
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
