// Generated from the card store by `just card header`: notes go below the end marker.
//! Together Forever {W}{W}
//! Enchantment
//!
//! When this enchantment enters, support 2. (Put a +1/+1 counter on each of up to two target
//! creatures.)
//! {1}: Choose target creature with a counter on it. When that creature dies this turn, return that
//! card to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TogetherForever
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{1}"), &[]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                with_any_counter(),
            ])))
            .effect(&delay_with(2, target())),
        Ability::triggered(&Trigger::carried_dies_this_turn())
            .effect(&return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOGETHER: &str = Card::TogetherForever;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A creature that changed control returns to its owner as it dies",
    )
    .interaction(&[Card::ActOfTreason, Card::Murder])
    .battlefield(
        P0,
        &[
            TOGETHER,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Swamp,
            Card::Swamp,
            Card::Swamp,
            Card::Plains,
        ],
    )
    .permanents(
        P1,
        const { &[Permanent::new(Prop::GreenCreature).counters(CounterKind::PlusOne, 1)] },
    )
    .hand(P0, &[Card::ActOfTreason, Card::Murder])
    .actions(&[
        ME.activates(TOGETHER, 1),
        Resolve,
        ME.casts(Card::ActOfTreason),
        Resolve,
        ME.casts(Card::Murder),
        Resolve,
        Resolve,
        THEM.has(Zone::Hand, Prop::GreenCreature, 1),
    ])];
}
