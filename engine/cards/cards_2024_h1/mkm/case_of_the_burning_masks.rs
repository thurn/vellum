// Generated from the card store by `just card header`: notes go below the end marker.
//! Case of the Burning Masks {1}{R}{R}
//! Enchantment — Case
//!
//! When this Case enters, it deals 3 damage to target creature an opponent controls.
//! To solve — Three or more sources you controlled dealt damage this turn. (If unsolved, solve at
//! the beginning of your end step.)
//! Solved — Sacrifice this Case: Exile the top three cards of your library. Choose one of them. You
//! may play that card this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseOfTheBurningMasks
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
        Ability::to_solve(&Condition::Compare(
            Amount::Tally(Players::You, Tally::DamageSources, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::Sacrifice)]))
            .solved()
            .effect(&sequence(&[
                exile(top_of_library(&you(), 3)),
                choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .card();
