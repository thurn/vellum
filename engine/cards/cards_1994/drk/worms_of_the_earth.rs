// Generated from the card store by `just card header`: notes go below the end marker.
//! Worms of the Earth {2}{B}{B}{B}
//! Enchantment
//!
//! Players can't play lands.
//! Lands can't enter the battlefield.
//! At the beginning of each upkeep, any player may sacrifice two lands of their choice or have this
//! enchantment deal 5 damage to that player. If a player does either, destroy this enchantment.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WormsOfTheEarth
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PlayLands,
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Enter(land()),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &first_willing(
                each_player(),
                &sequence(&[
                    one_of_by(
                        Players::ThatPlayer,
                        &[
                            sacrifice_chosen(Players::ThatPlayer, land(), 2),
                            deal_damage_to(Players::ThatPlayer, 5),
                        ],
                    ),
                    destroy(this()),
                ]),
                &sequence(&[]),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WORMS: &str = Card::WormsOfTheEarth;
    const FOREST: &str = Card::Forest;
    const SACRIFICE: Pick = Pick::Number { n: 0 };
    const DAMAGE: Pick = Pick::Number { n: 1 };

    const UPKEEP: Scenario = Scenario::new("upkeep")
        .at(1, P0, TurnStep::End)
        .battlefield(P0, &[WORMS])
        .library(P0, &[FOREST; 3])
        .library(P1, &[FOREST; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a land card an effect finds stays in the library")
            .interaction(&[Card::RampantGrowth])
            .battlefield(P0, &[FOREST, FOREST, WORMS])
            .hand(P0, &[Card::RampantGrowth])
            .library(P0, &[FOREST; 3])
            .actions(&[
                ME.casts(Card::RampantGrowth),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.controls(FOREST, 2),
                ME.has(Zone::Library, FOREST, 3),
            ]),
        Scenario::new("a creature that would enter as a copy of a land goes to the graveyard")
            .interaction(&[Card::LivingLands, Card::Clone])
            .battlefield(
                P0,
                &[
                    WORMS,
                    Card::LivingLands,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[FOREST])
            .hand(P0, &[Card::Clone])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(FOREST),
                ME.has(Zone::Graveyard, Card::Clone, 1),
                ME.controls(FOREST, 0),
            ]),
        UPKEEP
            .titled("the opponent sacrifices two lands in their upkeep to destroy it")
            .battlefield(P1, &[FOREST; 3])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.answers(DecisionKind::Mode, SACRIFICE),
                THEM.controls(FOREST, 1),
                THEM.life(20),
                ME.has(Zone::Graveyard, WORMS, 1),
            ]),
        UPKEEP
            .titled("a player with one land can only take the damage")
            .battlefield(P1, &[FOREST])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.answers(DecisionKind::Mode, DAMAGE),
                THEM.controls(FOREST, 1),
                THEM.life(15),
                ME.has(Zone::Graveyard, WORMS, 1),
            ]),
        UPKEEP
            .titled("its controller may be the one who takes the damage")
            .battlefield(P1, &[FOREST])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Done),
                ME.answers(DecisionKind::Mode, DAMAGE),
                ME.life(15),
                THEM.life(20),
                ME.has(Zone::Graveyard, WORMS, 1),
            ]),
        UPKEEP
            .titled("it stays when every player declines")
            .battlefield(P1, &[FOREST])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Done),
                ME.answers(DecisionKind::Mode, Pick::Done),
                ME.controls(WORMS, 1),
            ]),
    ];
}
