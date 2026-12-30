// Generated from the card store by `just card header`: notes go below the end marker.
//! Root Greevil {3}{G}
//! Creature — Beast, 2/3
//!
//! {2}{G}, {T}, Sacrifice this creature: Destroy all enchantments of the color of your choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootGreevil
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}{G}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        destroy(permanents(Filter::All(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Chosen(ChosenKind::Color),
        ]))),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GREEVIL: &str = Card::RootGreevil;

    pub const SCENARIOS: &[Scenario] = &[
        // Both players' enchantments of the chosen color go, and no other color's.
        Scenario::new("Root Greevil destroys every enchantment of the chosen color")
            .interaction(&[Card::SaprolingBurst, Card::KeldonTwilight])
            .battlefield(
                P0,
                &[
                    GREEVIL,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::SaprolingBurst,
                ],
            )
            .battlefield(P1, &[Card::SaprolingBurst, Card::KeldonTwilight])
            .actions(&[
                ME.activates(GREEVIL, 0),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                ME.has(Zone::Graveyard, Card::SaprolingBurst, 1),
                THEM.has(Zone::Graveyard, Card::SaprolingBurst, 1),
                THEM.controls(Card::KeldonTwilight, 1),
            ]),
    ];
}
