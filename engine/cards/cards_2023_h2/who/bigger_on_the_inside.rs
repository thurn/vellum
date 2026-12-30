// Generated from the card store by `just card header`: notes go below the end marker.
//! Bigger on the Inside {3}{R}{G}
//! Enchantment — Aura
//!
//! Enchant artifact or land
//! Enchanted permanent has "{T}: Target player adds two mana of any one color. The next spell they
//! cast this turn has cascade." (When they cast their next spell, they exile cards from the top of
//! their library until they exile a nonland card that costs less. They may cast it without paying
//! its mana cost. They put the exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player adds two mana of any one color", that player choosing it.
const TWO_OF_ONE_COLOR: Effect = add_mana_of_one_color(target_player(), Amount::Fixed(2));

pub static CARD: CardDef = Printed::BiggerOnTheInside
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::LAND),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            TWO_OF_ONE_COLOR,
            Effect::Keyword(&KeywordEffect::NextSpell(NextSpellEffect::NextCascadeFor(
                target_player(),
            ))),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
