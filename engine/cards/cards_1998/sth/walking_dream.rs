// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Dream {3}{U}
//! Creature — Illusion, 3/3
//!
//! This creature can't be blocked.
//! This creature doesn't untap during your untap step if an opponent controls two or more
//! creatures.
// End of the generated card header.

use crate::prelude::*;

/// "An opponent controls two or more creatures": one opponent alone.
const TWO_CREATURES: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
    ),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::WalkingDream
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&TWO_CREATURES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DREAM: &str = Card::WalkingDream;

    const fn setup(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::End)
            .library(P0, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        setup("An opponent's two creatures keep a tapped Walking Dream tapped")
            .permanents(P0, &[Permanent::new(DREAM).tapped()])
            .battlefield(P1, &[Prop::Vanilla, Prop::Vanilla])
            .actions(&[advance_to(3, TurnStep::Upkeep), ME.tapped(DREAM, 1)]),
        setup("Walking Dream untaps while the opponent has one creature")
            .permanents(P0, &[Permanent::new(DREAM).tapped()])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[advance_to(3, TurnStep::Upkeep), ME.tapped(DREAM, 0)]),
    ];
}
