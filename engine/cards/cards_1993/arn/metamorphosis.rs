// Generated from the card store by `just card header`: notes go below the end marker.
//! Metamorphosis {G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Add X mana of any one color, where X is 1 plus the sacrificed creature's mana value. Spend this
//! mana only to cast creature spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Metamorphosis
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[
        Ability::spell().effect(&add_restricted_mana_of_one_color(
            you(),
            Amount::Plus(
                1,
                &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
            ),
            &ManaRestriction {
                cast: creature(),
                from: ZoneSet::ALL,
                also: AlsoPays::Nothing,
                rider: None,
            },
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
