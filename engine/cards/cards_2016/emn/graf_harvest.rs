// Generated from the card store by `just card header`: notes go below the end marker.
//! Graf Harvest {B}
//! Enchantment
//!
//! Zombies you control have menace. (They can't be blocked except by two or more creatures.)
//! {3}{B}, Exile a creature card from your graveyard: Create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread f844fb068a61, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Graf Harvest
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::GrafHarvest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::Types(Types::CREATURE),
            )],
        ))
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
