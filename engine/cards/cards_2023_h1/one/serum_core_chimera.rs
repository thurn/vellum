// Generated from the card store by `just card header`: notes go below the end marker.
//! Serum-Core Chimera {2}{U}{R}
//! Creature — Phyrexian Chimera, 2/4
//!
//! Flying
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! Remove three oil counters from this creature: Draw a card. Then you may discard a nonland card.
//! When you discard a card this way, this creature deals 3 damage to target creature or
//! planeswalker. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerumCoreChimera
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Oil, 3)]))
            .effect(&sequence(&[
                draw(you(), 1),
                may_choose(
                    you(),
                    cards_in(Zone::Hand, &you(), nonland()),
                    Prompt::new(Purpose::Discard).most(1),
                ),
                discard_cards(those()),
                reflexive(Condition::Did, 2),
            ]))
            .as_a_sorcery(),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Serum-Core Chimera with only lands to discard deals no damage")
                .permanents(
                    P0,
                    &[Permanent::new(Card::SerumCoreChimera).counters(CounterKind::Oil, 3)],
                )
                .hand(P0, &[Card::Island])
                .library(P0, &[Card::Plains])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(Card::SerumCoreChimera, 1),
                    Resolve,
                    ME.has(Zone::Hand, Card::Plains, 1),
                    ME.has(Zone::Hand, Card::Island, 1),
                    THEM.has(Zone::Battlefield, Prop::Vanilla, 1),
                ]),
        ];
}
