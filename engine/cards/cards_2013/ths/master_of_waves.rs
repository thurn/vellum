// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Waves {3}{U}
//! Creature — Merfolk Wizard, 2/1
//!
//! Protection from red
//! Elemental creatures you control get +1/+1.
//! When this creature enters, create a number of 1/0 blue Elemental creature tokens equal to your
//! devotion to blue. (Each {U} in the mana costs of permanents you control counts toward your
//! devotion to blue.)
// End of the generated card header.
// Provisional (unread f6a6d4dcc191, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Master of Waves
static ELEMENTAL: CardDef = Token::ElementalTokenU.card();

pub static CARD: CardDef = Printed::MasterOfWaves
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Elemental),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        when_enters(&create_tokens_arriving(
            you(),
            &ELEMENTAL,
            Amount::Devotion {
                players: Players::You,
                colors: Colors::BLUE,
            },
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
