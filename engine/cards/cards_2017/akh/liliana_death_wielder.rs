// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana, Death Wielder {5}{B}{B}
//! Legendary Planeswalker — Liliana, loyalty 5
//!
//! +2: Put a -1/-1 counter on up to one target creature.
//! −3: Destroy target creature with a -1/-1 counter on it.
//! −10: Return all creature cards from your graveyard to the battlefield.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianaDeathWielder
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::MinusOne, 1)),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    with_counter(CounterKind::MinusOne),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-10)).effect(&return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::Types(Types::CREATURE),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LILIANA: &str = Card::LilianaDeathWielder;

    pub const SCENARIOS: &[Scenario] = &[
        // The -3 takes three loyalty and destroys the creature with the counter, which
        // can regenerate.
        Scenario::new("Liliana's -3 destroys a creature with a -1/-1 counter")
            .permanents(
                P0,
                &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 5)],
            )
            .permanents(
                P1,
                &[Permanent::new(Prop::GreenCreature).counters(CounterKind::MinusOne, 1)],
            )
            .battlefield(P1, &[Card::Plains])
            .hand(P1, &[Prop::Regeneration])
            .actions(&[
                ME.activates(LILIANA, 1),
                ME.targets(Prop::GreenCreature),
                ME.passes(),
                THEM.casts(Prop::Regeneration),
                THEM.targets(Prop::GreenCreature),
                Resolve,
                Resolve,
                THEM.controls(Prop::GreenCreature, 1),
                ME.has_loyalty(LILIANA, 2),
            ]),
        Scenario::new("Liliana's -3 needs a creature with a -1/-1 counter")
            .permanents(
                P0,
                &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 5)],
            )
            .permanents(
                P1,
                &[
                    Permanent::new(Prop::GreenCreature).counters(CounterKind::MinusOne, 1),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .actions(&[
                ME.activates(LILIANA, 1),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.controls(Prop::Vanilla, 1),
                ME.has_loyalty(LILIANA, 2),
            ]),
        // Only creature cards in your own graveyard come back.
        Scenario::new("Liliana's -10 returns your creature cards only")
            .permanents(
                P0,
                &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 10)],
            )
            .graveyard(P0, &[Prop::GreenCreature, Prop::Artifact])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(LILIANA, 2),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
