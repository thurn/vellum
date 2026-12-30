// Generated from the card store by `just card header`: notes go below the end marker.
//! Norn's Decree {2}{W}
//! Enchantment
//!
//! Whenever one or more creatures an opponent controls deal combat damage to you, that opponent
//! gets a poison counter.
//! Whenever a player attacks, if one or more players being attacked are poisoned, the attacking
//! player draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::phrases::A_POISONED_PLAYER_IS_ATTACKED;

/// "Whenever one or more creatures an opponent controls deal combat damage to you": once for each
/// opponent whose creatures do.
const HIT_BY_AN_OPPONENT: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
    Players::You,
);

pub static CARD: CardDef = Printed::NornsDecree
    .abilities(&[
        Ability::triggered(&HIT_BY_AN_OPPONENT).effect(&add_player_counters(
            that_player(),
            CounterKind::Poison,
            1,
        )),
        Ability::triggered(&const { Trigger::attack(Players::EachPlayer) })
            .only_if(&A_POISONED_PLAYER_IS_ATTACKED)
            .effect(&draw(ATTACKING_PLAYER, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use vellum_card::Seat;

    const DECREE: &str = Card::NornsDecree;
    /// A 2/1 and a 2/2 without first strike, and a 2/2 with it.
    const ELK: &str = Prop::Vanilla;
    const BEAR: &str = Prop::GreenCreature;
    const KNIGHT: &str = Card::WhiteKnight;
    const WALKER: &str = Prop::Planeswalker;
    const ISLAND: &str = Card::Island;

    const THIRD: Player = Player(P2);
    const POISONED: Counters = Counters {
        kind: CounterKind::Poison,
        count: 1,
    };

    const fn attacks(attacker: Player, defender: Seat) -> Action {
        attacker.answers(
            DecisionKind::AttackTarget,
            Pick::Player { player: defender },
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two creatures that hit you together give their controller one counter")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[DECREE])
            .battlefield(P1, &[ELK, BEAR, BEAR])
            .actions(&[
                THEM.attacks_with(ELK),
                attacks(THEM, P0),
                THEM.attacks_with(BEAR),
                attacks(THEM, P0),
                THEM.attacks_with(BEAR),
                attacks(THEM, P2),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.player_counters(CounterKind::Poison, 1),
                THIRD.player_counters(CounterKind::Poison, 0),
                ME.player_counters(CounterKind::Poison, 0),
            ]),
        Scenario::new("First-strike damage and regular damage give a counter each")
            .interaction(&[KNIGHT])
            .at(2, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[DECREE])
            .battlefield(P1, &[KNIGHT, BEAR])
            .actions(&[
                THEM.attacks_with(KNIGHT),
                THEM.attacks_with(BEAR),
                advance_to(2, TurnStep::PostcombatMain),
                THEM.player_counters(CounterKind::Poison, 2),
            ]),
        Scenario::new("An attack on a poisoned player draws one card for the attacking player")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .player_counters(P0, &[POISONED])
            .player_counters(P2, &[POISONED])
            .battlefield(P0, &[DECREE])
            .battlefield(P1, &[ELK, BEAR])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                THEM.attacks_with(ELK),
                attacks(THEM, P0),
                THEM.attacks_with(BEAR),
                attacks(THEM, P2),
                stack(1),
                Resolve,
                stack(0),
                THEM.has(Zone::Hand, ISLAND, 1),
                ME.has(Zone::Hand, ISLAND, 0),
            ]),
        Scenario::new("An attack on a player without poison counters draws nothing")
            .seats(3)
            .at(2, P1, TurnStep::BeginningOfCombat)
            .player_counters(P2, &[POISONED])
            .battlefield(P0, &[DECREE])
            .battlefield(P1, &[ELK])
            .actions(&[THEM.attacks_with(ELK), attacks(THEM, P0), stack(0)]),
        Scenario::new("An attack on only a poisoned player's planeswalker draws nothing")
            .at(1, P0, TurnStep::BeginningOfCombat)
            .player_counters(P1, &[POISONED])
            .battlefield(P0, &[DECREE, ELK])
            .battlefield(P1, &[WALKER])
            .actions(&[
                ME.attacks_with(ELK),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                stack(0),
            ]),
    ];
}
