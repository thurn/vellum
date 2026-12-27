// Generated from the card store by `just card header`: notes go below the end marker.
//! Wren's Run Packmaster {3}{G}
//! Creature — Elf Warrior, 5/5
//!
//! Champion an Elf (When this creature enters, sacrifice it unless you exile another Elf you
//! control. When this creature leaves the battlefield, that card returns to the battlefield.)
//! {2}{G}: Create a 2/2 green Wolf creature token.
//! Wolves you control have deathtouch.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wren's Run Packmaster
static WOLF: CardDef = Token::WolfToken.card();

pub static CARD: CardDef = Printed::WrensRunPackmaster
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Elf),
        })),
        Ability::champion_return(),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&create_tokens(you(), &WOLF, 1)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Wolf),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
