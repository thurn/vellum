// Generated from the card store by `just card header`: notes go below the end marker.
//! Creature Bond {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When enchanted creature dies, this Aura deals damage equal to that creature's toughness to the
//! creature's controller.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreatureBond
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Players(controller_of(that_card())),
            amount: Amount::Toughness(Objects::TriggeredOn),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (2, Reference::That(ReferenceNoun::Creature)),
        (3, Reference::The(ReferenceNoun::Creature)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller, not the Aura's.
        Scenario::new("an opponent's enchanted creature that dies deals damage to that opponent")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[Card::CreatureBond, Card::LightningBolt])
            .battlefield(P0, &[Card::Island, Card::Island, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::CreatureBond),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(Prop::Vanilla),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
    ];
}
