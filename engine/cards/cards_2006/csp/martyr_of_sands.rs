// Generated from the card store by `just card header`: notes go below the end marker.
//! Martyr of Sands {W}
//! Creature — Human Cleric, 1/1
//!
//! {1}, Reveal X white cards from your hand, Sacrifice this creature: You gain three times X life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MartyrOfSands
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[
            CostPart::reveal_x(Filter::Colors(Colors::WHITE)),
            CostPart::SACRIFICE,
        ],
    ))
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Times(3, &Amount::X),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SANDS: &str = Card::MartyrOfSands;
    const FLIER: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Martyr of Sands gains 3 life for each of two white cards revealed")
            .battlefield(P0, &[SANDS, Card::Plains])
            .hand(P0, &[SANDS, FLIER, Prop::Vanilla])
            .actions(&[
                ME.activates(SANDS, 0),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.picks(FLIER),
                ME.life(20),
                Resolve,
                ME.life(26),
                ME.has_cards(Zone::Hand, 3),
            ]),
        // One white card is chosen among two.
        Scenario::new("Martyr of Sands reveals fewer white cards than its player holds")
            .battlefield(P0, &[SANDS, Card::Plains])
            .hand(P0, &[SANDS, FLIER])
            .actions(&[
                ME.activates(SANDS, 0),
                ME.x(1),
                ME.picks(FLIER),
                Resolve,
                ME.life(23),
            ]),
    ];
}
