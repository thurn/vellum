// Generated from the card store by `just card header`: notes go below the end marker.
//! Sauron, the Lidless Eye {3}{B}{R}
//! Legendary Creature — Avatar Horror, 4/4
//!
//! When Sauron enters, gain control of target creature an opponent controls until end of turn.
//! Untap it. It gains haste until end of turn.
//! {1}{B}{R}: Creatures you control get +2/+0 until end of turn. Each opponent loses 2 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SauronTheLidlessEye
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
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
            ])),
        Ability::activated(Cost::mana(mana("{1}{B}{R}"))).effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            lose_life(each_opponent(), 2),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
