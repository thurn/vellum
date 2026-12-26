// Generated from the card store by `just card header`: notes go below the end marker.
//! Gift of Wrath {3}{R}
//! Enchantment — Aura
//!
//! Enchant artifact or creature
//! As long as enchanted permanent is a creature, it gets +2/+2 and has menace. (It can't be blocked
//! except by two or more creatures.)
//! When this Aura leaves the battlefield, create a 2/2 red Spirit creature token with menace.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gift of Wrath
static SPIRIT: CardDef = Token::SpiritTokenR22.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::GiftOfWrath
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Is(
                Objects::AttachedTo,
                Filter::Types(Types::CREATURE),
            )),
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::MENACE),
            ],
        }),
        Ability::triggered(&Trigger::LEAVES).effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
