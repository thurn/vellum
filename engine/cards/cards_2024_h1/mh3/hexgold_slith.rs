// Generated from the card store by `just card header`: notes go below the end marker.
//! Hexgold Slith {1}{W}
//! Creature — Slith, 2/1
//!
//! When this creature enters, you get {E}{E} (two energy counters).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, it gains first strike until end
//! of turn.
//! Whenever this creature deals combat damage to a player, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HexgoldSlith
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        whenever_attacks(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    ManaCost::NONE,
                    &[CostPart::PayCounters(CounterKind::Energy, 2)],
                ),
            ),
            if_then(
                if_you_do(),
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLITH: &str = Card::HexgoldSlith;
    const GUIDE: &str = Card::GuideOfSouls;
    const DELVER: &str = Card::DelverOfSecrets;
    const CLAIM: &str = Card::ClaimTheFirstborn;
    const ENERGY: CounterKind = CounterKind::Energy;

    const fn energy(count: u8) -> Counters {
        Counters {
            kind: ENERGY,
            count,
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Paying for the Guide leaves two energy for the Slith")
            .interaction(&[GUIDE])
            .battlefield(P0, &[GUIDE, SLITH, Prop::Vanilla, Card::Plains])
            .player_counters(P0, &[energy(5)])
            .player_counters(P1, &[energy(4)])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(SLITH),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, SLITH),
                stack(2),
                Resolve,
                ME.yes(),
                ME.player_counters(ENERGY, 2),
                ME.targets(SLITH),
                stack(2),
                Resolve,
                ME.counters(SLITH, CounterKind::Flying, 1),
                Resolve,
                ME.yes(),
                ME.player_counters(ENERGY, 0),
                THEM.player_counters(ENERGY, 4),
                stack(0),
            ]),
        Scenario::new("Spending the last two energy on the Slith skips the Guide's payment")
            .interaction(&[GUIDE])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P1, &[SLITH, GUIDE])
            .player_counters(P1, &[energy(2)])
            .player_counters(P0, &[energy(3)])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(SLITH),
                THEM.done_attacking(),
                THEM.chooses(DecisionKind::TriggerOrder, GUIDE),
                stack(2),
                Resolve,
                THEM.yes(),
                THEM.player_counters(ENERGY, 0),
                Resolve,
                stack(0),
                THEM.counters(SLITH, CounterKind::Flying, 0),
                ME.player_counters(ENERGY, 3),
            ]),
        Scenario::new("The player who stole the Slith pays for first strike")
            .interaction(&[CLAIM, DELVER])
            .battlefield(P0, &[Card::Mountain, DELVER])
            .permanents(
                P1,
                &[Permanent::new(SLITH), Permanent::new(DELVER).transformed()],
            )
            .hand(P0, &[CLAIM])
            .player_counters(P0, &[energy(3)])
            .player_counters(P1, &[energy(2)])
            .actions(&[
                ME.casts(CLAIM),
                ME.targets(SLITH),
                Resolve,
                ME.controls(SLITH, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(SLITH),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.player_counters(ENERGY, 1),
                THEM.player_counters(ENERGY, 2),
            ]),
    ];
}
