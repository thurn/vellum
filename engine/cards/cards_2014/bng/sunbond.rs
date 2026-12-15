// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbond {3}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "Whenever you gain life, put that many +1/+1 counters on this creature."
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunbond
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

    const SUNBOND: &str = Card::Sunbond;
    const NIGHTHAWK: &str = Card::VampireNighthawk;
    const SWORDS: &str = Card::SwordsToPlowshares;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sunbond gives Vampire Nighthawk two counters for its combat damage")
            .battlefield(
                P0,
                &[
                    NIGHTHAWK,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(P1, &[Permanent::new(Prop::GreenCreature).tapped()])
            .hand(P0, &[SUNBOND])
            .actions(&[
                ME.casts(SUNBOND),
                ME.targets(NIGHTHAWK),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(NIGHTHAWK),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(22),
                THEM.life(18),
                ME.counters(NIGHTHAWK, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Sunbond triggers when combat leaves you with less life")
            .battlefield(
                P0,
                &[
                    NIGHTHAWK,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .hand(P0, &[SUNBOND])
            .actions(&[
                ME.casts(SUNBOND),
                ME.targets(NIGHTHAWK),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.attacks_with(Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::Blocker, NIGHTHAWK),
                ME.chooses(DecisionKind::BlockTarget, Prop::GreenCreature),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(19),
                ME.counters(NIGHTHAWK, CounterKind::PlusOne, 2),
            ]),
        Scenario::new("Sunbond counts life gained by the enchanted creature's controller")
            .interaction(&[SWORDS])
            .battlefield(
                P0,
                &[
                    Prop::Flier,
                    Prop::GreenCreature,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenWhiteCreature])
            .hand(P0, &[SUNBOND, SWORDS, SWORDS])
            .actions(&[
                ME.casts(SUNBOND),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                ME.life(23),
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
                ME.casts(SWORDS),
                ME.targets(Prop::GreenWhiteCreature),
                Resolve,
                THEM.life(23),
                Resolve,
                THEM.counters(Prop::Vanilla, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("Returning Sunbond to hand ends the granted ability")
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
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
            .hand(P0, &[SUNBOND, SWORDS])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.casts(SUNBOND),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(SUNBOND),
                Resolve,
                ME.has(Zone::Hand, SUNBOND, 1),
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                ME.life(23),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 0),
            ]),
    ];
}
