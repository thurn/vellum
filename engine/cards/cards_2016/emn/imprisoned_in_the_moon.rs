// Generated from the card store by `just card header`: notes go below the end marker.
//! Imprisoned in the Moon {2}{U}
//! Enchantment — Aura
//!
//! Enchant creature, land, or planeswalker
//! Enchanted permanent is a colorless land with "{T}: Add {C}" and loses all other card types and
//! abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn enchanted(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications,
    }
}

pub static CARD: CardDef = Printed::ImprisonedInTheMoon
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(
            Types::CREATURE
                .union(Types::LAND)
                .union(Types::PLANESWALKER),
        ))),
        Ability::static_ability(&enchanted(&[Modification::SetColors(Colors::NONE)])),
        Ability::static_ability(&enchanted(&[Modification::SetTypes(Types::LAND)])),
        Ability::static_ability(&enchanted(&[
            Modification::LoseAllAbilities,
            Modification::grant(0),
        ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
