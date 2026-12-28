// Generated from the card store by `just card header`: notes go below the end marker.
//! Sins of the Father {3}{B}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Each opponent sacrifices a nontoken creature of their choice.
//! II — For each opponent, you create a 2/1 red Klingon Warrior creature token with haste.
//! III — Exile target player's graveyard. Each opponent loses life equal to the number of creature
//! cards exiled this way.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sins of the Father
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::SinsOfTheFather
    .abilities(&[
        Ability::chapter(1).effect(&sacrifice_chosen(
            each_opponent(),
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            1,
        )),
        Ability::chapter(2).effect(&create_tokens_arriving(
            you(),
            &KLINGON_WARRIOR,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::chapter(3)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(graveyard_of(&target_player())),
                for_each_player(
                    each_opponent(),
                    &Effect::LoseLife {
                        player: that_player(),
                        amount: Amount::Count(&Objects::Matching(
                            &Objects::Those,
                            Filter::Types(Types::CREATURE),
                        )),
                    },
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card()
    .creating(&[&KLINGON_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Chapter III counts the sacrificed creature and the one already in the graveyard.
        Scenario::new("all three chapters")
            .interaction(&[Card::Juggernaut])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[Card::GrizzlyBears])
            .graveyard(P1, &[Card::Juggernaut])
            .hand(P0, &[Card::SinsOfTheFather])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .library(P1, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::SinsOfTheFather),
                Resolve,
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.controls(Token::KlingonWarriorToken.name, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(5, TurnStep::Draw),
                ME.passes(),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
