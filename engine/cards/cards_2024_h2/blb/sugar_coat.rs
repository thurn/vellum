// Generated from the card store by `just card header`: notes go below the end marker.
//! Sugar Coat {2}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature or Food
//! Enchanted permanent is a colorless Food artifact with "{2}, {T}, Sacrifice this artifact: You
//! gain 3 life" and loses all other card types and abilities.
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

pub static CARD: CardDef = Printed::SugarCoat
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            creature(),
            Filter::Subtype(Subtype::Food),
        ]))),
        Ability::static_ability(&enchanted(&[Modification::SetColors(Colors::NONE)])),
        Ability::static_ability(&enchanted(&[Modification::SetTypes(Types::ARTIFACT)])),
        Ability::static_ability(&enchanted(&[Modification::SetSubtype(Subtype::Food)])),
        Ability::static_ability(&enchanted(&[
            Modification::LoseAllAbilities,
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&gain_life(you(), 3)),
    ])
    .card();
