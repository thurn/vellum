// Generated from the card store by `just card header`: notes go below the end marker.
//! Oasis Ritualist {3}{G}
//! Creature — Snake Druid, 2/4
//!
//! {T}: Add one mana of any color.
//! {T}, Exert this creature: Add two mana of any one color. (An exerted creature won't untap during
//! your next untap step.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OasisRitualist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::EXERT]),
            ManaSet::any_color(2),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RITUALIST: &str = Card::OasisRitualist;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("exerted for two mana, it stays tapped through one untap step")
            .battlefield(P0, &[RITUALIST])
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(RITUALIST, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(5, TurnStep::Upkeep),
                ME.tapped(RITUALIST, 0),
            ]),
        Scenario::new("a payment that another land completes exerts nothing")
            .battlefield(P0, &[RITUALIST, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.tapped(RITUALIST, 1),
                advance_to(3, TurnStep::Upkeep),
                ME.tapped(RITUALIST, 0),
            ]),
    ];
}
