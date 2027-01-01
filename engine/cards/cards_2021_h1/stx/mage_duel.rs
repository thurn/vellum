// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Duel {2}{G}
//! Sorcery
//!
//! This spell costs {2} less to cast if you've cast another instant or sorcery spell this turn.
//! Target creature you control gets +1/+2 until end of turn. Then it fights target creature you
//! don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_INSTANT_OR_SORCERY: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::InstantsAndSorceriesCast,
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MageDuel
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&ANOTHER_INSTANT_OR_SORCERY),
        Ability::spell()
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
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 2)],
                    Duration::EndOfTurn,
                ),
                fight(nth_target(0), nth_target(1)),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blossoming Calm cast first lets Mage Duel cost {2} less")
            .interaction(&[
                Card::AkroanJailer,
                Card::BlossomingCalm,
                Card::SilvercoatLion,
            ])
            .seed(0)
            .at(1, P0, TurnStep::Untap)
            .battlefield(P0, &[Card::Plains, Card::Forest, Card::AkroanJailer])
            .hand(P0, &[Card::MageDuel, Card::BlossomingCalm])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::BlossomingCalm),
                Action::cast(P0, Card::MageDuel),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::AkroanJailer,
                    token: false,
                    power: 2,
                    toughness: 3,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AkroanJailer,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
            ]),
        Scenario::new("A sorcery cast first lets Mage Duel cost two less")
            .interaction(&[Card::AkroanJailer, Card::FestivalOfTrokin])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Plains, Card::Forest, Card::AkroanJailer])
            .hand(P0, &[Card::MageDuel, Card::FestivalOfTrokin])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::SilvercoatLion])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::FestivalOfTrokin),
                Action::cast(P0, Card::MageDuel),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::AkroanJailer,
                    token: false,
                    power: 2,
                    toughness: 3,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::AkroanJailer,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::SilvercoatLion),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 22,
                }),
            ]),
    ];
}
