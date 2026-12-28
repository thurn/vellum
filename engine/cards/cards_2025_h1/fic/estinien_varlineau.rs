// Generated from the card store by `just card header`: notes go below the end marker.
//! Estinien Varlineau {2}{W}{B}
//! Legendary Creature — Elf Warrior, 3/3
//!
//! Whenever you cast a noncreature spell, put a +1/+1 counter on Estinien Varlineau. It gains
//! flying until end of turn.
//! At the beginning of your second main phase, you draw X cards and lose X life, where X is the
//! number of your opponents who were dealt combat damage by Estinien Varlineau or a Dragon this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The number of your opponents who were dealt combat damage by Estinien Varlineau or a Dragon
/// this turn", each once.
const X: Amount = Amount::PlayersWho(
    Players::EachOpponent,
    &Condition::Any(&[
        Condition::DealtCombatDamageByThis(Players::You),
        Condition::DealtCombatDamageBy {
            players: Players::You,
            sources: &Filter::Subtype(Subtype::Dragon),
        },
    ]),
);

pub static CARD: CardDef = Printed::EstinienVarlineau
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: X,
                },
                Effect::LoseLife {
                    player: you(),
                    amount: X,
                },
            ]))
            .where_x(),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).says_you_at(&[0]).joined(&[Join::And]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn at(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const ESTINIEN: &str = Card::EstinienVarlineau;
    const DRAGON: &str = Card::ShivanDragon;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const BLINK: &str = Card::Cloudshift;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Estinien counts an opponent he hit and another a Dragon hit")
            .interaction(&[DRAGON])
            .seats(3)
            .battlefield(P0, &[ESTINIEN, DRAGON])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ESTINIEN),
                at(ME, THEM),
                ME.attacks_with(DRAGON),
                at(ME, Player(P2)),
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                Resolve,
                THEM.life(17),
                Player(P2).life(15),
                ME.life(18),
                ME.has_cards(Zone::Hand, 2),
            ]),
        Scenario::new("An opponent Estinien and a Dragon both hit counts once")
            .interaction(&[DRAGON])
            .seats(3)
            .battlefield(P0, &[ESTINIEN, DRAGON, Prop::GreenCreature])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ESTINIEN),
                at(ME, THEM),
                ME.attacks_with(DRAGON),
                at(ME, THEM),
                // The creature that hits the other opponent is no Dragon.
                ME.attacks_with(Prop::GreenCreature),
                at(ME, Player(P2)),
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                Resolve,
                THEM.life(12),
                Player(P2).life(18),
                ME.life(19),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // His ability reads what he did as he last existed on the battlefield.
        Scenario::new("Estinien exiled in response still counts the opponent he hit")
            .interaction(&[SWORDS])
            .battlefield(P0, &[ESTINIEN])
            .battlefield(P1, &[PLAINS])
            .hand(P1, &[SWORDS])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(ESTINIEN),
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                ME.passes(),
                // Nobody can do more, so his ability resolves next: 20 + 3 - 1 life.
                THEM.casts(SWORDS),
                Resolve,
                ME.controls(ESTINIEN, 0),
                ME.life(22),
                ME.has_cards(Zone::Hand, 1),
            ]),
        // The Dragon is gone, but it was one as it dealt the damage. The Estinien who returned is
        // another object, which has dealt none.
        Scenario::new("A Dragon that left still counts, and an Estinien who returned does not")
            .interaction(&[DRAGON, SWORDS, BLINK])
            .seats(3)
            .battlefield(P0, &[ESTINIEN, DRAGON, PLAINS, PLAINS])
            .hand(P0, &[BLINK, SWORDS])
            .library(P0, &[PLAINS; 4])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ESTINIEN),
                at(ME, THEM),
                ME.attacks_with(DRAGON),
                at(ME, Player(P2)),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
                Player(P2).life(15),
                ME.casts(SWORDS),
                ME.targets(DRAGON),
                Resolve,
                Resolve,
                ME.life(25),
                // Estinien is the only target.
                ME.casts(BLINK),
                Resolve,
                Resolve,
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                Resolve,
                ME.life(24),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
