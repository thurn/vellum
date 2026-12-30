// Generated from the card store by `just card header`: notes go below the end marker.
//! Regeneration {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! {G}: Regenerate enchanted creature. (The next time that creature would be destroyed this turn,
//! instead tap it, remove it from combat, and heal all damage on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Regeneration
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(Objects::AttachedTo)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AURA: &str = Card::Regeneration;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the enchanted creature survives lethal damage")
            .interaction(&[Card::LightningBolt])
            .hand(P0, &[AURA])
            .battlefield(P0, &[BEARS, Card::Forest, Card::Forest, Card::Forest])
            .hand(P1, &[Card::LightningBolt])
            .battlefield(P1, &[Card::Mountain])
            .actions(&[
                ME.casts(AURA),
                Resolve,
                ME.activates(AURA, 1),
                Resolve,
                ME.passes(),
                THEM.casts(Card::LightningBolt),
                THEM.targets(BEARS),
                ME.controls(BEARS, 1),
                ME.controls(AURA, 1),
            ]),
        Scenario::new("only green mana activates it")
            .hand(P0, &[AURA])
            .battlefield(P0, &[BEARS, Card::Forest, Card::Forest, Card::Island])
            .actions(&[ME.casts(AURA), Resolve, ME.can_activate(AURA, false)]),
    ];
}
