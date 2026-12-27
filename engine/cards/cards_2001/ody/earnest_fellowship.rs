// Generated from the card store by `just card header`: notes go below the end marker.
//! Earnest Fellowship {1}{W}
//! Enchantment
//!
//! Each creature has protection from each of its colors.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarnestFellowship
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(creature()),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::ColorsOf(
            &Objects::Those,
        ))],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Pyroclasm deals 2 damage to each creature. "A creature with no color does not gain any
        // Protection ability."
        Scenario::new("a red creature is dealt no damage by a red source, and a colorless one is")
            .interaction(&[Card::Pyroclasm, Card::GoblinPiker, Card::Memnite])
            .battlefield(
                P0,
                &[
                    Card::EarnestFellowship,
                    Card::Mountain,
                    Card::Mountain,
                    Card::GoblinPiker,
                ],
            )
            .hand(P0, &[Card::Pyroclasm])
            .battlefield(P1, &[Card::GrizzlyBears, Card::GoblinPiker, Card::Memnite])
            .actions(&[
                ME.casts(Card::Pyroclasm),
                Resolve,
                ME.controls(Card::GoblinPiker, 1),
                THEM.controls(Card::GoblinPiker, 1),
                THEM.controls(Card::GrizzlyBears, 0),
                THEM.controls(Card::Memnite, 0),
            ]),
    ];
}
