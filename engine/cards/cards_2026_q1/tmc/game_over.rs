// Generated from the card store by `just card header`: notes go below the end marker.
//! Game Over {3}{B}{B}
//! Sorcery
//!
//! This spell costs {2} less to cast if a player's life total is less than or equal to half their
//! starting life total.
//! Destroy all creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GameOver
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::PlayersWho(
                Players::EachPlayer,
                &Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Half {
                        of: &Amount::StartingLife(Players::You),
                        round_up: false,
                    },
                ),
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell().effect(&destroy(permanents(Filter::Types(Types::CREATURE)))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAME_OVER: &str = Card::GameOver;
    const COMMANDER: &str = Card::HeliodGodOfTheSun;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Game Over costs less when an opponent is at half their starting life")
            .battlefield(P0, &[Card::Swamp; 5])
            .battlefield(P1, &[Prop::Vanilla])
            .life(P1, 10)
            .hand(P0, &[GAME_OVER])
            .actions(&[
                ME.casts(GAME_OVER),
                Resolve,
                ME.tapped(Card::Swamp, 3),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("Game Over costs full price with every player above half")
            .battlefield(P0, &[Card::Swamp; 5])
            .life(P1, 11)
            .hand(P0, &[GAME_OVER])
            .actions(&[ME.casts(GAME_OVER), Resolve, ME.tapped(Card::Swamp, 5)]),
        Scenario::new("Game Over measures half against the 40 life of Commander")
            .format(GameFormat::Commander)
            .command_zone(P0, &[COMMANDER])
            .command_zone(P1, &[COMMANDER])
            .battlefield(P0, &[Card::Swamp; 5])
            .life(P1, 20)
            .hand(P0, &[GAME_OVER])
            .interaction(&[COMMANDER])
            .actions(&[ME.casts(GAME_OVER), Resolve, ME.tapped(Card::Swamp, 3)]),
    ];
}
