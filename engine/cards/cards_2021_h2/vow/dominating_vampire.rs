// Generated from the card store by `just card header`: notes go below the end marker.
//! Dominating Vampire {1}{R}{R}
//! Creature — Vampire, 3/3
//!
//! When this creature enters, gain control of target creature with mana value less than or equal to
//! the number of Vampires you control until end of turn. Untap that creature. It gains haste until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DominatingVampire
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Vampire),
                        Filter::Whose(&Players::You),
                    ])))),
                ),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
