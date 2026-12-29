// Generated from the card store by `just card header`: notes go below the end marker.
//! Willie Lumpkin, Postman {W}{U}
//! Legendary Creature — Human Citizen, 1/3
//!
//! Willie Lumpkin can't be blocked.
//! Whenever Willie Lumpkin deals combat damage to an opponent, you draw a card and that player may
//! draw a card. If they do, that player can't attack you or permanents you control during their
//! next turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CANT_ATTACK_YOU_NEXT_TURN: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttackYouOrYourPlaneswalkers(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::Any,
    }),
    when: When::Never,
};

pub static CARD: CardDef = Printed::WillieLumpkinPostman
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent))
            .effect(&sequence(&[
                draw(you(), 1),
                may(that_player(), &draw(that_player(), 1)),
                if_then(
                    if_you_do(),
                    &change_rule(&CANT_ATTACK_YOU_NEXT_TURN, Duration::DuringTheirNextTurn),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WILLIE: &str = Card::WillieLumpkinPostman;

    pub const SCENARIOS: &[Scenario] = &[
        // In a 3-player game, once P1 accepts the draw P1 can attack only P2 during P1's next turn.
        Scenario::new("Willie Lumpkin: accepting the draw bars attacking you next turn")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[WILLIE])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WILLIE),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.answers(DecisionKind::YesNo, Pick::Yes),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                Player(P2).life(18),
            ]),
        Scenario::new("Willie Lumpkin: declining the draw lets them attack you next turn")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[WILLIE])
            .battlefield(P1, &[Prop::Vanilla])
            .library(P0, &[Card::Plains; 3])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WILLIE),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.answers(DecisionKind::YesNo, Pick::No),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
    ];
}
