// Generated from the card store by `just card header`: notes go below the end marker.
//! Chromatic Orrery {7}
//! Legendary Artifact
//!
//! You may spend mana as though it were mana of any color.
//! {T}: Add {C}{C}{C}{C}{C}.
//! {5}, {T}: Draw a card for each color among permanents you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChromaticOrrery
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAsAnyColorForAnything,
            when: When::AsUsual,
        }),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 5)),
        Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP])).effect(&Effect::Draw {
            player: you(),
            count: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GROWTH: &str = Card::GiantGrowth;
    const SHOCK: &str = Card::Shock;

    /// Whether `player` can cast `card` from their hand.
    const fn can_cast(player: Player, card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: player.seat(),
            zone: Zone::Hand,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Chromatic Orrery lets only its controller spend red mana as green")
            .interaction(&[GROWTH, SHOCK])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[Card::ChromaticOrrery, Card::Mountain, Card::GrizzlyBears],
            )
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[GROWTH])
            // The Shock gives the opponent something to do, so that they get priority.
            .hand(P1, &[GROWTH, SHOCK])
            .actions(&[
                can_cast(THEM, SHOCK, true),
                can_cast(THEM, GROWTH, false),
                THEM.passes(),
                can_cast(ME, GROWTH, true),
            ]),
        Scenario::new("Chromatic Orrery draws a card for each color among your permanents")
            .interaction(&[Card::SliverOverlord])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::ChromaticOrrery,
                    Card::SliverOverlord,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::ChromaticOrrery, 2),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Hand,
                    card: None,
                    count: 5,
                }),
            ]),
    ];
}
