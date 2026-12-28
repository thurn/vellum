// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast, Erudite Aerialist {3}{G/U}
//! Legendary Creature — Mutant Scientist Hero, 3/3
//!
//! As long as you've put one or more +1/+1 counters on Beast this turn, he has flying.
//! Whenever Beast deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastEruditeAerialist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: Some(Condition::Is(
                Objects::This,
                Filter::PutPlusOneCounterOnThisTurn,
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BEAST: &str = Card::BeastEruditeAerialist;
    /// "{3}{W}: Put a +1/+1 counter on target creature."
    const SENTINELS: &str = Card::HighSentinelsOfArashin;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] = &[
        // The potential blocker has neither flying nor reach, so its controller is not asked.
        Scenario::new("Beast flies on the turn you put a +1/+1 counter on him")
            .interaction(&[SENTINELS])
            .battlefield(P0, &[BEAST, SENTINELS, PLAINS, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(SENTINELS, 1),
                ME.targets(BEAST),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEAST),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(16),
            ]),
        Scenario::new("A counter from an earlier turn does not let Beast fly")
            .permanents(
                P0,
                &[Permanent::new(BEAST).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(BEAST),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        Scenario::new("A +1/+1 counter that an opponent puts on Beast does not let him fly")
            .interaction(&[SENTINELS])
            .battlefield(P0, &[BEAST])
            .battlefield(
                P1,
                &[SENTINELS, Prop::Vanilla, PLAINS, PLAINS, PLAINS, PLAINS],
            )
            .actions(&[
                THEM.activates(SENTINELS, 1),
                THEM.targets(BEAST),
                ME.counters(BEAST, CounterKind::PlusOne, 1),
                ME.attacks_with(BEAST),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];
}
