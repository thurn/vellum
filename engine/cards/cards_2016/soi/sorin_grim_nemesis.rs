// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Grim Nemesis {4}{W}{B}
//! Legendary Planeswalker — Sorin, loyalty 6
//!
//! +1: Reveal the top card of your library and put that card into your hand. Each opponent loses
//! life equal to its mana value.
//! −X: Sorin deals X damage to target creature or planeswalker and you gain X life.
//! −9: Create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the
//! highest life total among all players.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VAMPIRE_KNIGHT: CardDef = Token::VampireKnightToken
    .keywords(Keywords::LIFELINK)
    .card();

pub static CARD: CardDef = Printed::SorinGrimNemesis
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            return_to_hand(those()),
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::ManaValue(those()),
            },
        ])),
        Ability::activated(Cost::loyalty_x())
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::X,
                },
            ])),
        Ability::activated(Cost::loyalty(-9)).effect(&create_tokens_arriving(
            you(),
            &VAMPIRE_KNIGHT,
            Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
            Arrival::NONE,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[
            (0, Reference::That(ReferenceNoun::Card)),
            (1, Reference::It),
        ]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card()
    .creating(&[&VAMPIRE_KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SORIN: &str = Card::SorinGrimNemesis;
    const KNIGHT: &str = "Vampire Knight Token";

    const READY: Scenario = Scenario::setup().permanents(
        P0,
        &[Permanent::new(SORIN).counters(CounterKind::Loyalty, 9)],
    );

    pub const SCENARIOS: &[Scenario] = &[
        READY
            .titled("An opponent with the most life sets the number of tokens")
            .life(P0, 3)
            .life(P1, 5)
            .actions(&[ME.activates(SORIN, 2), Resolve, ME.controls(KNIGHT, 5)]),
        READY
            .titled("Players tied for the most life are counted once")
            .life(P0, 4)
            .life(P1, 4)
            .actions(&[ME.activates(SORIN, 2), Resolve, ME.controls(KNIGHT, 4)]),
        READY
            .titled("The highest life total is read among all six players")
            .seats(6)
            .life(P0, 2)
            .life(P1, 3)
            .life(P2, 1)
            .life(P3, 4)
            .life(P4, 2)
            .life(P5, 7)
            .actions(&[ME.activates(SORIN, 2), Resolve, ME.controls(KNIGHT, 7)]),
        READY
            .titled("Each opponent loses the mana value of the card put into the hand")
            .seats(3)
            .life(P1, 20)
            .life(P2, 20)
            .library(P0, &[Prop::Flier])
            .actions(&[
                ME.activates(SORIN, 0),
                Resolve,
                ME.has(Zone::Hand, Prop::Flier, 1),
                THEM.life(17),
                Player(P2).life(17),
            ]),
        READY
            .titled("X is both the damage and the life gained")
            .life(P0, 10)
            .battlefield(P1, &[Prop::Planeswalker])
            .actions(&[
                ME.activates(SORIN, 1),
                ME.x(3),
                ME.targets(Prop::Planeswalker),
                Resolve,
                THEM.controls(Prop::Planeswalker, 0),
                ME.life(13),
            ]),
    ];
}
