// Generated from the card store by `just card header`: notes go below the end marker.
//! Ammit Eternal {2}{B}
//! Creature — Zombie Crocodile Demon, 5/5
//!
//! Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
//! Whenever an opponent casts a spell, put a -1/-1 counter on this creature.
//! Whenever this creature deals combat damage to a player, remove all -1/-1 counters from it.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmmitEternal
    .abilities(&[
        Ability::afflict(3),
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .effect(&add_counters(Objects::This, CounterKind::MinusOne, 1)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Counters(
            CounterEffect::RemoveCounters {
                objects: Objects::This,
                kind: Some(CounterKind::MinusOne),
                count: Amount::Counters(Objects::This, CounterKind::MinusOne),
                up_to: false,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMMIT: &str = Card::AmmitEternal;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Ammit Eternal makes the defending player lose 3 life once before combat damage",
        )
        .battlefield(P0, &[Prop::Flier, Card::Island, Card::Island, Card::Island])
        .permanents(
            P0,
            &[Permanent::new(AMMIT).counters(CounterKind::MinusOne, 2)],
        )
        .hand(P0, &[Prop::Removal])
        .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(AMMIT),
            ME.attacks_with(Prop::Flier),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
            THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            THEM.life(20),
            Resolve,
            THEM.life(17),
            ME.life(20),
            // Return one blocker to avoid a damage assignment decision. The flier's damage
            // does not remove Ammit Eternal's counters.
            ME.casts(Prop::Removal),
            ME.targets(Prop::Vanilla),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.counters(AMMIT, CounterKind::MinusOne, 2),
        ]),
        Scenario::new("Ammit Eternal shrinks when an opponent casts Lightning Bolt")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[BOLT])
            .battlefield(P0, &[AMMIT, Card::Island, Card::Island])
            .hand(P0, &[Prop::Instant])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[BOLT, BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                stack(2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.pt(AMMIT, 4, 4),
                ME.counters(AMMIT, CounterKind::MinusOne, 1),
                ME.life(17),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(Prop::Instant),
                advance_to(1, TurnStep::PostcombatMain),
                ME.counters(AMMIT, CounterKind::MinusOne, 2),
                ME.life(17),
            ]),
        Scenario::new("Ammit Eternal deals 3 damage unblocked and removes both -1/-1 counters")
            .permanents(
                P0,
                &[Permanent::new(AMMIT).counters(CounterKind::MinusOne, 2)],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(AMMIT),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(17),
                stack(1),
                Resolve,
                ME.counters(AMMIT, CounterKind::MinusOne, 0),
                ME.pt(AMMIT, 5, 5),
            ]),
    ];
}
