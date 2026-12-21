// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Joiner {2}{G}
//! Creature — Elf Druid, 1/2
//!
//! {T}: Add an amount of {G} equal to this creature's power.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianJoiner
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Power(Objects::This),
        )],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JOINER: &str = Card::ViridianJoiner;

    pub const SCENARIOS: &[Scenario] = &[
        // Playing the Island gives the player priority again after Marsh Gas resolves.
        // The castable Equipment keeps Forge from passing over the mana ability.
        Scenario::new("Viridian Joiner with negative power taps for no mana")
            .interaction(&[Card::MarshGas])
            .battlefield(P0, &[JOINER, Card::Swamp])
            .hand(P0, &[Card::MarshGas, Card::Island, Prop::Equipment])
            .actions(&[
                ME.casts(Card::MarshGas),
                Resolve,
                ME.plays(Card::Island),
                ME.pt(JOINER, -1, 2),
                ME.activates(JOINER, 0),
                ME.tapped(JOINER, 1),
                ME.mana(ManaColor::Green, 0),
            ]),
    ];
}
