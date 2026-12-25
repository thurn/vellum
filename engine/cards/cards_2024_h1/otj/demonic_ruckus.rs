// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Ruckus {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has menace and trample.
//! When this Aura is put into a graveyard from the battlefield, draw a card.
//! Plot {R} (You may pay {R} and exile this card from your hand. Cast it as a sorcery on a later
//! turn without paying its mana cost. Plot only as a sorcery.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemonicRuckus
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::MENACE.union(Keywords::TRAMPLE)),
            ],
        }),
        Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1)),
        Ability::plot(mana("{R}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
