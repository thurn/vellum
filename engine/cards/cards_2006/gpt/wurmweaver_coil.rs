// Generated from the card store by `just card header`: notes go below the end marker.
//! Wurmweaver Coil {4}{G}{G}
//! Enchantment — Aura
//!
//! Enchant green creature
//! Enchanted creature gets +6/+6.
//! {G}{G}{G}, Sacrifice this Aura: Create a 6/6 green Wurm creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Wurmweaver Coil
static WURM: CardDef = Token::WurmToken.card();

pub static CARD: CardDef = Printed::WurmweaverCoil
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::GREEN),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(6, 6)],
        }),
        Ability::activated(Cost::of(mana("{G}{G}{G}"), &[CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &WURM, 1)),
    ])
    .card()
    .creating(&[&WURM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
