// Generated from the card store by `just card header`: notes go below the end marker.
//! Walking Dream {3}{U}
//! Creature — Illusion, 3/3
//!
//! This creature can't be blocked.
//! This creature doesn't untap during your untap step if an opponent controls two or more
//! creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WalkingDream
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Most(
                Players::EachOpponent,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("stays tapped while one opponent controls two creatures")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(Card::WalkingDream).tapped()])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::WalkingDream, 1),
            ]),
        Scenario::new("untaps while the opponent controls only one creature")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(Card::WalkingDream).tapped()])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(Card::WalkingDream, 0),
            ]),
    ];
}
