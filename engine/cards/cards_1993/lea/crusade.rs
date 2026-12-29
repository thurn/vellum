// Generated from the card store by `just card header`: notes go below the end marker.
//! Crusade {W}{W}
//! Enchantment
//!
//! White creatures get +1/+1.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crusade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::WHITE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player's white 3/1 is a 4/2, and the green 2/2 stays as printed.
        Scenario::new("every player's white creatures get +1/+1")
            .battlefield(P0, &[Card::Crusade, Prop::Flier])
            .battlefield(P1, &[Prop::Flier, Prop::GreenCreature])
            .actions(&[
                ME.pt(Prop::Flier, 4, 2),
                THEM.pt(Prop::Flier, 4, 2),
                THEM.pt(Prop::GreenCreature, 2, 2),
            ]),
    ];
}
