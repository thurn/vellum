// Generated from the card store by `just card header`: notes go below the end marker.
//! Miss Highwater {2}{B}{B}
//! Legendary Creature — Demon Advisor, 5/3
//!
//! Menace
//! Whenever Miss Highwater deals combat damage to a player who doesn't have a contract counter,
//! they may discard their hand. If they do, they draw seven cards and get a contract counter. For
//! as long as they have a contract counter, when they lose the game, for each artifact and creature
//! they controlled, create a token that's a copy of it.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NO_CONTRACT_COUNTER: Condition = Condition::Compare(
    Amount::PlayerCounters(Players::You, CounterKind::Contract),
    Comparison::Equal,
    Amount::Fixed(0),
);

const PLAYER_WITHOUT_CONTRACT: Players = Players::Who(&Players::EachPlayer, &NO_CONTRACT_COUNTER);

const ARTIFACT_OR_CREATURE: Filter = Filter::AnyOf(&[
    Filter::Types(Types::ARTIFACT),
    Filter::Types(Types::CREATURE),
]);

pub static CARD: CardDef = Printed::MissHighwater
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(
            &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER.whose(PLAYER_WITHOUT_CONTRACT),
        )
        .effect(&sequence(&[
            may_pay_cost(that_player(), Cost::part(&CostPart::DiscardHand)),
            if_then(
                Condition::Did,
                &sequence(&[
                    draw(that_player(), 7),
                    add_player_counters(that_player(), CounterKind::Contract, 1),
                    grant_trigger_about(1, that_player()),
                ]),
            ),
        ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::PlayerLoses,
                vellum_card::Subject::A(ARTIFACT_OR_CREATURE),
            )
            .whose(Players::ThatPlayer)
            .next()
            .until(Duration::WhilePlayerHas(CounterKind::Contract)),
        )
        .effect(&create_copy(you(), Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HIGHWATER: &str = Card::MissHighwater;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "contracted player loses in 3-player game and controller copies their artifacts and creatures",
        )
        .seats(3)
        .interaction(&[Card::LightningBolt])
        .life(P1, 8)
        .battlefield(P0, &[HIGHWATER])
        .hand(P0, &[Card::Mountain, Card::LightningBolt])
        .battlefield(P1, &[Prop::Artifact, Prop::Vanilla])
        .hand(P1, &[Card::Island])
        .library(P1, &[Card::Plains; 8])
        .battlefield(P2, &[Prop::Flier])
        .actions(&[
            ME.passes(),
            ME.attacks_with(HIGHWATER),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            // P1 accepts to discard their hand, draws 7, and gets a contract counter.
            Player(P1).yes(),
            Player(P1).life(3),
            Player(P1).has_cards(Zone::Hand, 7),
            // Finish P1 off in postcombat main.
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(Card::Mountain),
            ME.casts(Card::LightningBolt),
            ME.targets_player(Player(P1)),
            Resolve,
            // Miss Highwater's delayed trigger resolves, creating copies of P1's artifact and creature.
            Resolve,
            ME.has(Zone::Battlefield, Prop::Artifact, 1),
            ME.has(Zone::Battlefield, Prop::Vanilla, 1),
            Player(P2).has(Zone::Battlefield, Prop::Flier, 1),
        ]),
    ];
}
