// Generated from the card store by `just card header`: notes go below the end marker.
//! Canyon Drake {2}{R}{R}
//! Creature — Drake, 1/2
//!
//! Flying
//! {1}, Discard a card at random: This creature gets +2/+0 until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CanyonDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard_at_random(1)])).effect(
            &modify(this(), &[Modification::ModifyPt(2, 0)], Duration::EndOfTurn),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Canyon Drake discards a card to get +2/+0")
            .battlefield(P0, &[Card::CanyonDrake, Card::Mountain])
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.activates(Card::CanyonDrake, 0),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                Resolve,
                ME.pt(Card::CanyonDrake, 3, 2),
            ])];
}
