// Generated from the card store by `just card header`: notes go below the end marker.
//! Sandstorm Crasher {3}{R}
//! Creature — Minotaur Berserker Wizard, 3/4
//!
//! Trample
//! You may exert this creature as it attacks. When you do, create a tapped and attacking token
//! that's a copy of target creature you control. Sacrifice the token at the beginning of the next
//! end step. (An exerted creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandstormCrasher
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::exert(Some(AbilityIx::new(1))),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                create_copies_arriving(
                    you(),
                    target(),
                    Amount::Fixed(1),
                    None,
                    &Arrival::attacking(each_opponent()),
                ),
                delay_with(2, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::The(ReferenceNoun::Token)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
