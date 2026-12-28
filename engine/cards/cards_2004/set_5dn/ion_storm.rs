// Generated from the card store by `just card header`: notes go below the end marker.
//! Ion Storm {2}{R}
//! Enchantment
//!
//! {1}{R}, Remove a +1/+1 counter or a charge counter from a permanent you control: This
//! enchantment deals 2 damage to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IonStorm
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::remove_counter_from(
                CounterKind::PlusOne,
                Filter::Any,
            )]),
            Cost::of_parts(&[CostPart::remove_counter_from(
                CounterKind::Charge,
                Filter::Any,
            )]),
        ])],
    ))
    .target(&TargetSpec::any_target())
    .effect(&deal_damage_to_any_target(2))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ion Storm takes a charge counter from an artifact for 2 damage")
            .battlefield(P0, &[Card::IonStorm, Card::Mountain, Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(Prop::Equipment).counters(CounterKind::Charge, 2)],
            )
            .actions(&[
                ME.activates(Card::IonStorm, 0),
                ME.targets_player(THEM),
                ME.counters(Prop::Equipment, CounterKind::Charge, 1),
                Resolve,
                THEM.life(18),
                ME.life(20),
            ]),
        Scenario::new("Ion Storm takes a +1/+1 counter from a creature to destroy another")
            .battlefield(P0, &[Card::IonStorm, Card::Mountain, Card::Mountain])
            .permanents(
                P0,
                &[Permanent::new(Prop::GreenWhiteCreature).counters(CounterKind::PlusOne, 1)],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(Card::IonStorm, 0),
                ME.targets(Prop::Vanilla),
                ME.counters(Prop::GreenWhiteCreature, CounterKind::PlusOne, 0),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
