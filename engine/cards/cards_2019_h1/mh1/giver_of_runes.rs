// Generated from the card store by `just card header`: notes go below the end marker.
//! Giver of Runes {W}
//! Creature — Kor Cleric, 1/2
//!
//! {T}: Another target creature you control gains protection from colorless or from the color of
//! your choice until end of turn.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiverOfRunes
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(creature_you_control()).other())
        .effect(&modify(
            target(),
            &[Modification::AddProtection(
                Protection::ColorlessOrChosenColor,
            )],
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIVER: &str = Card::GiverOfRunes;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The other creature gains protection from red in response, so Lightning Bolt's only
        // target is illegal and it does nothing.
        Scenario::new("Giver of Runes protects another creature from Lightning Bolt")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, GIVER, Prop::Flier])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(Prop::Flier),
                ME.activates(GIVER, 0),
                ME.chooses_color(Colors::RED),
                ME.controls(Prop::Flier, 1),
            ]),
    ];
}
