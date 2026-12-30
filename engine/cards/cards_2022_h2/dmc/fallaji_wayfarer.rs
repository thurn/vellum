// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallaji Wayfarer {2}{G}
//! Creature — Human Scout, 2/4
//!
//! Fallaji Wayfarer is all colors. This ability doesn't affect its color identity. (It can be in
//! any deck whose commander's color identity includes green.)
//! Multicolored spells you cast have convoke. (Your creatures can help cast those spells. Each
//! creature you tap while casting a multicolored spell pays for {1} or one mana of a color that
//! creature is.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Multicolored spells you cast have convoke."
static CONVOKE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantPayment {
        spells: Filter::Multicolored,
        keyword: Keywords::CONVOKE,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::FallajiWayfarer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::SetColors(Colors::ALL)],
        }),
        Ability::rule_change(&CONVOKE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
