// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigardian Paladin {2}{G}{W}
//! Creature — Human Knight, 4/4
//!
//! As long as you've put one or more +1/+1 counters on a creature this turn, this creature has
//! trample and lifelink.
//! {1}{G}{W}: Target creature you control with a +1/+1 counter on it gains trample and lifelink
//! until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigardianPaladin
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::PutCounterOnCreature(CounterKind::PlusOne),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::LIFELINK),
            )],
        }),
        Ability::activated(Cost::mana(mana("{1}{G}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::TRAMPLE.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PALADIN: &str = Card::SigardianPaladin;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[
        // Whose creature it is doesn't matter, only who puts the counter there.
        Scenario::new("Sigardian Paladin has lifelink after you put a counter on any creature")
            .interaction(&[Card::Battlegrowth])
            .hand(P0, &[Card::Battlegrowth])
            .battlefield(P0, &[PALADIN, Card::Forest])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(Card::Battlegrowth),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(24),
                THEM.life(16),
            ]),
        Scenario::new("Sigardian Paladin has no lifelink as an opponent puts a counter on it")
            .interaction(&[Card::Battlegrowth])
            .hand(P1, &[Card::Battlegrowth])
            .battlefield(P0, &[PALADIN])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(PALADIN),
                THEM.casts(Card::Battlegrowth),
                ME.pt(PALADIN, 5, 5),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.life(15),
            ]),
        // "If the effect doesn't specify a player, the object's controller puts those counters on
        // it" (CR 122.6a): Arcbound Worker enters with one. Welcoming Vampire then reads its power.
        Scenario::new("Sigardian Paladin counts the counter your creature enters with")
            .interaction(&[
                Card::ArcboundWorker,
                Card::FairgroundsTrumpeter,
                Card::WelcomingVampire,
            ])
            .hand(P0, &[Card::ArcboundWorker])
            .battlefield(
                P0,
                &[
                    PALADIN,
                    Card::FairgroundsTrumpeter,
                    Card::WelcomingVampire,
                    Card::Forest,
                ],
            )
            .library(P0, &[Card::Forest, Card::Forest])
            .actions(&[
                ME.casts(Card::ArcboundWorker),
                Resolve,
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(24),
                THEM.life(16),
            ]),
        Scenario::new("Sigardian Paladin counts counters put on several creatures at once")
            .interaction(&[Card::InspiringRoar, Card::FairgroundsTrumpeter])
            .hand(P0, &[Card::InspiringRoar])
            .battlefield(
                P0,
                &[
                    PALADIN,
                    Card::FairgroundsTrumpeter,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.casts(Card::InspiringRoar),
                Resolve,
                ME.pt(PALADIN, 5, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(25),
                THEM.life(15),
            ]),
        // The opponent who pays tribute puts its counters (CR 702.104a), also the one more that
        // Hardened Scales adds to them.
        Scenario::new("Sigardian Paladin has no lifelink as an opponent pays tribute")
            .interaction(&[Card::SnakeOfTheGoldenGrove, Card::HardenedScales])
            .hand(P0, &[Card::SnakeOfTheGoldenGrove])
            .battlefield(
                P0,
                &[
                    PALADIN,
                    Card::HardenedScales,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::SnakeOfTheGoldenGrove),
                Resolve,
                THEM.yes(),
                ME.counters(Card::SnakeOfTheGoldenGrove, CounterKind::PlusOne, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(20),
                THEM.life(16),
            ]),
        Scenario::new("Sigardian Paladin has lifelink after you add to tribute counters")
            .interaction(&[Card::SnakeOfTheGoldenGrove, Card::Battlegrowth])
            .hand(P0, &[Card::SnakeOfTheGoldenGrove, Card::Battlegrowth])
            .battlefield(
                P0,
                &[
                    PALADIN,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::SnakeOfTheGoldenGrove),
                Resolve,
                THEM.yes(),
                ME.casts(Card::Battlegrowth),
                ME.targets(Card::SnakeOfTheGoldenGrove),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(24),
                THEM.life(16),
            ]),
        // Master Biomancer's two counters are yours and tribute's three are not. They enter at
        // once, so Simic Ascendancy triggers once, for all five.
        Scenario::new("Sigardian Paladin has lifelink as your counters enter beside tribute's")
            .interaction(&[
                Card::SnakeOfTheGoldenGrove,
                Card::MasterBiomancer,
                Card::SimicAscendancy,
            ])
            .hand(P0, &[Card::SnakeOfTheGoldenGrove])
            .battlefield(
                P0,
                &[
                    PALADIN,
                    Card::MasterBiomancer,
                    Card::SimicAscendancy,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .actions(&[
                ME.casts(Card::SnakeOfTheGoldenGrove),
                Resolve,
                THEM.yes(),
                stack(1),
                Resolve,
                ME.counters(Card::SimicAscendancy, CounterKind::Growth, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PALADIN),
                ME.done_attacking(),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(24),
                THEM.life(16),
            ]),
    ];
}
