// Generated from the card store by `just card header`: notes go below the end marker.
//! Waxmane Baku {2}{W}
//! Creature — Spirit, 2/2
//!
//! Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
//! {1}, Remove X ki counters from this creature: Tap X target creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaxmaneBaku
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Ki, 1))),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove_x(CounterKind::Ki)],
        ))
        .target(&TargetSpec::exactly_x(TargetKind::Permanent, creature()))
        .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAKU: &str = Card::WaxmaneBaku;

    pub const SCENARIOS: &[Scenario] = &[
        // Four counters, but only three creatures to target: X is 0 to 3.
        Scenario::new("X counts the targets and is no more than there are creatures")
            .permanents(
                P0,
                &[
                    Permanent::new(BAKU).counters(CounterKind::Ki, 4),
                    Permanent::new(Card::Plains),
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenCreature])
            .actions(&[
                ME.activates(BAKU, 1),
                ME.deciding(DecisionKind::X, 4),
                ME.x(2),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::GreenCreature),
                ME.counters(BAKU, CounterKind::Ki, 2),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
                THEM.tapped(Prop::GreenCreature, 1),
                ME.tapped(BAKU, 0),
            ]),
    ];
}
