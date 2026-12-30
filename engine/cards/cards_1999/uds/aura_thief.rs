// Generated from the card store by `just card header`: notes go below the end marker.
//! Aura Thief {3}{U}
//! Creature — Illusion, 2/2
//!
//! Flying
//! When this creature dies, you gain control of all enchantments. (You don't get to move Auras.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuraThief
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&modify(
        permanents(Filter::Types(Types::ENCHANTMENT)),
        &[Modification::Control],
        Duration::Indefinite,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("When it dies you gain control of an opponent's enchantment")
            .battlefield(P0, &[Card::Mountain, Card::AuraThief, Prop::Vanilla])
            .battlefield(P1, &[Card::GloriousAnthem])
            .hand(P0, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt, Card::GloriousAnthem])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::AuraThief),
                Resolve,
                Resolve,
                ME.controls(Card::GloriousAnthem, 1),
                THEM.controls(Card::GloriousAnthem, 0),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        Scenario::new("An opponent's Aura Thief takes your enchantment")
            .battlefield(P0, &[Card::Mountain, Card::GloriousAnthem])
            .battlefield(P1, &[Card::AuraThief])
            .hand(P0, &[Card::LightningBolt])
            .interaction(&[Card::LightningBolt, Card::GloriousAnthem])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.targets(Card::AuraThief),
                Resolve,
                Resolve,
                THEM.controls(Card::GloriousAnthem, 1),
            ]),
    ];
}
