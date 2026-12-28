// Generated from the card store by `just card header`: notes go below the end marker.
//! Vision Quest {X}{U}{R}
//! Sorcery
//!
//! Search your library and/or graveyard for an artifact creature card with mana value X or less and
//! put it onto the battlefield with X additional +1/+1 counters on it. If X is 4 or greater, it
//! gains haste until end of turn. If you search your library this way, shuffle.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VisionQuest
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::SearchZones {
            searcher: you(),
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                creature(),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::X),
            ]),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefieldWithCounted {
                kind: CounterKind::PlusOne,
                count: &Amount::X,
            },
            either: true,
        },
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(4)),
            &modify(
                those(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const QUEST: &str = Card::VisionQuest;
    const THOPTER: &str = Prop::ColorlessCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With X of 4 the card enters with four counters and haste")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[QUEST])
                .graveyard(P0, &[THOPTER])
                .actions(&[
                    ME.casts(QUEST),
                    ME.x(4),
                    Resolve,
                    ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                    ME.picks_up_to(THOPTER),
                    ME.pt(THOPTER, 4, 6),
                    ME.counters(THOPTER, CounterKind::PlusOne, 4),
                    ME.attacks_with(THOPTER),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                ]),
        ];
}
