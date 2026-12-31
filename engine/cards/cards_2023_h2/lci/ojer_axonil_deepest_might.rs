// Generated from the card store by `just card header`: notes go below the end marker.
//! Ojer Axonil, Deepest Might {2}{R}{R}
//! Legendary Creature — God, 4/4
//!
//! Trample
//! If a red source you control would deal an amount of noncombat damage less than Ojer Axonil's
//! power to an opponent, that source deals damage equal to Ojer Axonil's power instead.
//! When Ojer Axonil dies, return it to the battlefield tapped and transformed under its owner's
//! control.
//!
//! Temple of Power
//! Land
//!
//! (Transforms from Ojer Axonil, Deepest Might.)
//! {T}: Add {R}.
//! {2}{R}, {T}: Transform this land. Activate only if red sources you controlled dealt 4 or more
//! noncombat damage this turn and only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_DAMAGE: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::NoncombatDamage(ManaColor::Red),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = card_with_shape(
    Card::OjerAxonilDeepestMight,
    PrintedShape::OjerAxonilDeepestMight,
    &[
        Printed::OjerAxonilDeepestMight
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::replacing(&damage_at_least(
                    &DamageMatch {
                        source: Filter::All(&[yours(), Filter::Colors(Colors::RED)]),
                        to: Some(Recipients::Players(Players::EachOpponent)),
                        combat: Some(false),
                    },
                    &Amount::Power(Objects::This),
                )),
                Ability::triggered(&Trigger::DIES)
                    .effect(&return_transformed_tapped(this_card_in_graveyard())),
            ]),
        Printed::TempleOfPower.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
            Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
                .only_if(&FOUR_DAMAGE)
                .as_a_sorcery()
                .effect(&transform(this())),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ojer Axonil raises Lava Axe's damage after Giant Growth makes it larger")
            .interaction(&[Card::GiantGrowth, Card::LavaAxe, Card::Taiga])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::OjerAxonilDeepestMight,
                    Card::Taiga,
                    Card::Taiga,
                    Card::Taiga,
                    Card::Taiga,
                    Card::Taiga,
                    Card::Taiga,
                ],
            )
            .hand(P0, &[Card::LavaAxe, Card::GiantGrowth])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::LavaAxe),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                Action::cast(P0, Card::GiantGrowth),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 13,
                }),
            ]),
        Scenario::new("Ojer Axonil raises Hellrider's 1 damage to its power")
            .interaction(&[Card::Hellrider, Card::RagingGoblin])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::OjerAxonilDeepestMight,
                    Card::Hellrider,
                    Card::RagingGoblin,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::RagingGoblin),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 15,
                }),
            ]),
        Scenario::new("Sakashima copying Ojer Axonil stays in the graveyard when destroyed")
            .interaction(&[
                Card::DoomBlade,
                Card::SakashimaTheImpostor,
                Card::UndergroundSea,
            ])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::OjerAxonilDeepestMight,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                    Card::UndergroundSea,
                ],
            )
            .hand(P0, &[Card::SakashimaTheImpostor, Card::DoomBlade])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::SakashimaTheImpostor),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::ChooseUpTo, Card::OjerAxonilDeepestMight),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::SakashimaTheImpostor,
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SakashimaTheImpostor,
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::DoomBlade),
                Action::choose(P0, DecisionKind::Target, Card::SakashimaTheImpostor),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::OjerAxonilDeepestMight,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::SakashimaTheImpostor),
                    count: 1,
                }),
            ]),
    ];
}
