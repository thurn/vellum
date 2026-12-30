// Generated from the card store by `just card header`: notes go below the end marker.
//! Maeve, Insidious Singer {2}{U}{U}
//! Legendary Creature — Siren, 3/4
//!
//! {2}{U}: Goad target creature. Whenever that creature attacks one of your opponents this turn,
//! you draw a card. (A goaded creature attacks each combat if able and attacks a player other than
//! you if able, until your next turn.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MaeveInsidiousSinger
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{U}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[goad(target()), delay_with(1, target())])),
        // "That creature" is the one the first ability goaded.
        Ability::triggered(
            &const {
                Trigger::of(TriggerEvent::Attacks, Subject::Carried(Filter::Any))
                    .attacking(Players::EachOpponent)
                    .until(Duration::EndOfTurn)
            },
        )
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn attacks(attacker: Player, defender: Player) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player {
                player: defender.seat(),
            },
        )
    }

    const MAEVE: &str = Card::MaeveInsidiousSinger;

    const POD: Scenario = Scenario::setup()
        .seats(3)
        .battlefield(
            P0,
            &[
                MAEVE,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Island,
            ],
        )
        .battlefield(P1, &[Prop::Vanilla])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 2]);

    const fn goads(card: &'static str) -> [Action; 3] {
        [ME.activates(MAEVE, 0), ME.targets(card), Resolve]
    }
    const VANILLA: [Action; 3] = goads(Prop::Vanilla);
    const OWN: [Action; 3] = goads(MAEVE);

    pub const SCENARIOS: &[Scenario] = &[
        POD.titled("The goaded creature attacks another opponent and you draw a card")
            .at(2, P1, TurnStep::Upkeep)
            .actions(&[
                VANILLA[0],
                VANILLA[1],
                VANILLA[2],
                // It must attack, and P2 is the one player it may attack, so nothing is asked.
                advance_to(2, TurnStep::DeclareAttackers),
                stack(1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).life(18),
            ]),
        POD.titled("Each activation this turn draws a card of its own")
            .at(2, P1, TurnStep::Upkeep)
            .actions(&[
                VANILLA[0],
                VANILLA[1],
                VANILLA[2],
                THEM.passes(),
                VANILLA[0],
                VANILLA[1],
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_cards(Zone::Hand, 2),
            ]),
        POD.titled("The goad outlasts the turn, but the card does not")
            .actions(&[
                VANILLA[0],
                VANILLA[1],
                VANILLA[2],
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                advance_to(2, TurnStep::PostcombatMain),
                Player(P2).life(18),
                ME.has_cards(Zone::Hand, 0),
            ]),
        POD.titled("Your own goaded creature draws a card as it attacks an opponent")
            .actions(&[
                OWN[0],
                OWN[1],
                OWN[2],
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                attacks(ME, Player(P2)),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
