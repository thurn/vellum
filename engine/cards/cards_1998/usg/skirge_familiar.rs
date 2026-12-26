// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirge Familiar {4}{B}
//! Creature — Phyrexian Imp, 3/2
//!
//! Flying
//! Discard a card: Add {B}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkirgeFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        ManaSet::one(ManaColor::Black),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAMILIAR: &str = Card::SkirgeFamiliar;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Skirge Familiar discards a land for black mana")
                .battlefield(P0, &[FAMILIAR])
                .hand(P0, &[Card::Forest])
                .actions(&[
                    ME.activates(FAMILIAR, 0),
                    ME.mana(ManaColor::Black, 1),
                    ME.has(Zone::Graveyard, Card::Forest, 1),
                ]),
        ];
}
