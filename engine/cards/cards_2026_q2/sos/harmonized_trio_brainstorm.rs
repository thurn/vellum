// Generated from the card store by `just card header`: notes go below the end marker.
//! Harmonized Trio {U}
//! Creature — Merfolk Bard Wizard, 1/1
//!
//! {T}, Tap two untapped creatures you control: This creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Brainstorm {U}
//! Instant
//!
//! Draw three cards, then put two cards from your hand on top of your library in any order.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::HarmonizedTrioBrainstorm,
    PrintedShape::HarmonizedTrio,
    &[
        Printed::HarmonizedTrio.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::tap_n(creature(), 2),
        ]))
        .effect(&PREPARE)]),
        Printed::Brainstorm.abilities(&[
            Ability::spell().effect(&sequence(&[draw(you(), 3), put_back(you(), 2)]))
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Harmonized Trio taps itself and two other creatures")
                .interaction(&[Card::GrizzlyBears])
                .battlefield(
                    P0,
                    &[
                        Card::HarmonizedTrioBrainstorm,
                        Card::GrizzlyBears,
                        Card::GrizzlyBears,
                    ],
                )
                .actions(&[
                    ME.activates("Harmonized Trio", 0),
                    ME.tapped("Harmonized Trio", 1),
                    ME.tapped(Card::GrizzlyBears, 2),
                    Resolve,
                    ME.has(Zone::Exile, "Brainstorm", 1),
                ]),
        ];
}
