// Generated from the card store by `just card header`: notes go below the end marker.
//! Tolsimir Wolfblood {4}{G}{W}
//! Legendary Creature — Elf Warrior, 3/4
//!
//! Other green creatures you control get +1/+1.
//! Other white creatures you control get +1/+1.
//! {T}: Create Voja, a legendary 2/2 green and white Wolf creature token.
// End of the generated card header.
// Provisional (unread ea22a656043a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tolsimir Wolfblood
static VOJA: CardDef = Token::Voja.card();

pub static CARD: CardDef = Printed::TolsimirWolfblood
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::GREEN),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Colors(Colors::WHITE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &VOJA, 1)),
    ])
    .card()
    .creating(&[&VOJA]);
