// Generated from the card store by `just card header`: notes go below the end marker.
//! On Wings of Gold {3}{W}
//! Enchantment
//!
//! Creatures you control that are Zombies and/or tokens get +1/+1 and have flying.
//! Whenever one or more cards leave your graveyard, create a 1/1 white Zombie creature token.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: On Wings of Gold
static ZOMBIE: CardDef = Token::ZombieTokenW.card();

pub static CARD: CardDef = Printed::OnWingsOfGold
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::AnyOf(&[Filter::Subtype(Subtype::Zombie), Filter::Token]),
            ])),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
