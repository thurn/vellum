// Generated from the card store by `just card header`: notes go below the end marker.
//! Heliod, God of the Sun {3}{W}
//! Legendary Enchantment Creature — God, 5/6
//!
//! Indestructible
//! As long as your devotion to white is less than five, Heliod isn't a creature. (Each {W} in the
//! mana costs of permanents you control counts toward your devotion to white.)
//! Other creatures you control have vigilance.
//! {2}{W}{W}: Create a 2/1 white Cleric enchantment creature token.
// End of the generated card header.
// Provisional (unread 7e0bff70c0f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Heliod, God of the Sun
static CLERIC: CardDef = Token::ClericTokenW.card();

pub static CARD: CardDef = Printed::HeliodGodOfTheSun
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::WHITE,
                },
                Comparison::LessThan,
                Amount::Fixed(5),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
        }),
        Ability::activated(Cost::mana(mana("{2}{W}{W}"))).effect(&create_tokens(you(), &CLERIC, 1)),
    ])
    .card()
    .creating(&[&CLERIC]);
