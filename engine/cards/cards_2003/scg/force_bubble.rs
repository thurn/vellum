// Generated from the card store by `just card header`: notes go below the end marker.
//! Force Bubble {2}{W}{W}
//! Enchantment
//!
//! If damage would be dealt to you, put that many depletion counters on this enchantment instead.
//! When there are four or more depletion counters on this enchantment, sacrifice it.
//! At the beginning of each end step, remove all depletion counters from this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForceBubble
    .abilities(&[
        Ability::replacing(&Replacement::damage_as_counters_on_this(
            &DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Players(Players::You)),
                combat: None,
            },
            CounterKind::Depletion,
        )),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Depletion),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )))
        .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer)).effect(
            &Effect::Counters(CounterEffect::RemoveCounters {
                objects: this(),
                kind: Some(CounterKind::Depletion),
                count: Amount::Counters(this(), CounterKind::Depletion),
                up_to: false,
            }),
        ),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Damage puts depletion counters, which the end step removes")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::ForceBubble])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(20),
                ME.counters(Card::ForceBubble, CounterKind::Depletion, 3),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.counters(Card::ForceBubble, CounterKind::Depletion, 0),
            ]),
        Scenario::new("Four or more depletion counters have it sacrificed")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::ForceBubble])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[BOLT, BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                Resolve,
                ME.life(20),
                ME.has(Zone::Graveyard, Card::ForceBubble, 1),
            ]),
    ];
}
