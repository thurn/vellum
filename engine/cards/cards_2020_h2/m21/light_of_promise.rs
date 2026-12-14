// Generated from the card store by `just card header`: notes go below the end marker.
//! Light of Promise {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever you gain life, put that many +1/+1 counters on this creature."
// End of the generated card header.

use crate::prelude::*;

/// Grants the enchanted creature a life-gain trigger whose counters are the amount gained.
/// "You" in the granted ability is the creature's controller, and "this creature" is the
/// creature, not the Aura.
pub static CARD: CardDef = Printed::LightOfPromise
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&Effect::AddCounters {
            objects: Objects::This,
            kind: CounterKind::PlusOne,
            count: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LIGHT: &str = Card::LightOfPromise;
    const SWORDS: &str = Card::SwordsToPlowshares;

    pub const SCENARIOS: &[Scenario] = &[
        // Exiling your own 3-power Flier gains 3 life, one event: three counters on the
        // enchanted creature, and none on Grizzly Bears beside it.
        Scenario::new("Light of Promise's creature gets a counter for each life you gain")
            .interaction(&[SWORDS])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::GrizzlyBears,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[LIGHT, SWORDS])
            .actions(&[
                ME.casts(LIGHT),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                ME.life(23),
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
                ME.counters(Card::GrizzlyBears, CounterKind::PlusOne, 0),
            ]),
        // The opponent gaining life is not "you".
        Scenario::new("Light of Promise ignores an opponent's life gain")
            .interaction(&[SWORDS])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[LIGHT, SWORDS])
            .actions(&[
                ME.casts(LIGHT),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                THEM.life(23),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
        // With the Aura gone, the creature no longer has the ability.
        Scenario::new("A creature no longer enchanted by Light of Promise gets no counters")
            .interaction(&[SWORDS])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[LIGHT, SWORDS])
            .actions(&[
                ME.casts(LIGHT),
                ME.targets(Prop::Flier),
                Resolve,
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                ME.life(23),
                ME.has(Zone::Graveyard, LIGHT, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
        // Vampire Nighthawk (2/3, lifelink) blocks the opponent's 3-power Flier: it gains 2
        // life as it is dealt lethal damage, and dies before its trigger can resolve.
        Scenario::new(
            "Light of Promise's counters come too late for a creature dealt lethal damage",
        )
        .battlefield(
            P0,
            &[
                Card::VampireNighthawk,
                Card::Plains,
                Card::Plains,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Prop::Flier])
        .hand(P0, &[LIGHT])
        .actions(&[
            ME.casts(LIGHT),
            ME.targets(Card::VampireNighthawk),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::Flier),
            ME.chooses(DecisionKind::Blocker, Card::VampireNighthawk),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(22),
            ME.has(Zone::Graveyard, Card::VampireNighthawk, 1),
            ME.has(Zone::Graveyard, LIGHT, 1),
            THEM.has(Zone::Graveyard, Prop::Flier, 1),
        ]),
    ];
}
