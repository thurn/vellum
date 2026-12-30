// Generated from the card store by `just card header`: notes go below the end marker.
//! Cadaverous Bloom {3}{B}{G}
//! Enchantment
//!
//! Exile a card from your hand: Add {B}{B} or {G}{G}.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CadaverousBloom
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::exile(1, Zone::Hand, Filter::Any)]),
        ManaSet {
            colors: (1 << ManaColor::Black.index()) | (1 << ManaColor::Green.index()),
            amount: 2,
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLOOM: &str = Card::CadaverousBloom;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Exiling a card with Cadaverous Bloom pays for a green creature")
                .battlefield(P0, &[BLOOM])
                .hand(P0, &[Prop::GreenCreature, Card::Swamp])
                .actions(&[
                    ME.activates(BLOOM, 0),
                    ME.picks(Card::Swamp),
                    ME.chooses_color(Colors::GREEN),
                    ME.casts(Prop::GreenCreature),
                    Resolve,
                    ME.has(Zone::Exile, Card::Swamp, 1),
                    ME.controls(Prop::GreenCreature, 1),
                ]),
        ];
}
