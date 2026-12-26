// Generated from the card store by `just card header`: notes go below the end marker.
//! Bankrupt in Blood {1}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice two creatures.
//! Draw three cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BankruptInBlood
    .additional_cost(&[CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 2)])
    .abilities(&[Ability::spell().effect(&draw(you(), 3))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BANKRUPT: &str = Card::BankruptInBlood;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Bankrupt in Blood sacrifices exactly two creatures and draws three cards",
    )
    .battlefield(
        P0,
        &[
            Card::Swamp,
            Card::Swamp,
            Prop::Vanilla,
            Prop::Flier,
            Prop::GreenCreature,
        ],
    )
    .library(P0, &[Card::Swamp; 4])
    .hand(P0, &[BANKRUPT])
    .actions(&[
        ME.casts(BANKRUPT),
        ME.picks(Prop::Vanilla),
        ME.picks(Prop::Flier),
        Resolve,
        ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ME.has(Zone::Graveyard, Prop::Flier, 1),
        ME.controls(Prop::GreenCreature, 1),
        ME.has_cards(Zone::Hand, 3),
    ])];
}
