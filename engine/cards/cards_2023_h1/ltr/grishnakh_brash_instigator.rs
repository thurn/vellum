// Generated from the card store by `just card header`: notes go below the end marker.
//! Grishnákh, Brash Instigator {2}{R}
//! Legendary Creature — Goblin Soldier, 1/1
//!
//! When Grishnákh enters, amass Orcs 2. When you do, until end of turn, gain control of target
//! nonlegendary creature an opponent controls with power less than or equal to the amassed Army's
//! power. Untap that creature. It gains haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ORC_ARMY, ORCS};

pub static CARD: CardDef = Printed::GrishnakhBrashInstigator
    .abilities(&[
        when_enters(&sequence(&[
            amass(ORCS, 2),
            reflexive_carrying_objects(Condition::Did, 1, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                Filter::Whose(&Players::EachOpponent),
                Filter::Stat {
                    stat: Stat::Power,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(&Amount::Power(Objects::Carried)),
                },
            ])))
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card()
    .creating(&[&ORC_ARMY]);
