// Generated from the card store by `just card header`: notes go below the end marker.
//! Caribou Range {2}{W}{W}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Enchanted land has "{W}{W}, {T}: Create a 0/1 white Caribou creature token."
//! Sacrifice a Caribou token: You gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static CARIBOU: CardDef = unprinted_token(
    "Caribou Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Caribou]),
    Colors::WHITE,
    Some((0, 1)),
)
.card();

pub static CARD: CardDef = Printed::CaribouRange
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::All(&[
            Filter::Subtype(Subtype::Caribou),
            Filter::Token,
        ]))]))
        .effect(&gain_life(you(), 1)),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &CARIBOU,
            1,
        )),
    ])
    .card()
    .creating(&[&CARIBOU]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
