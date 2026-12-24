// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Belenon {2}{W}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, create a 2/2 white and blue Knight creature token with vigilance.
//!
//! Belenon War Anthem
//! Enchantment
//!
//! Creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 091e3271a8bf, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Invasion of Belenon // Belenon War Anthem
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfBelenon,
    PrintedShape::InvasionOfBelenon,
    &[
        Printed::InvasionOfBelenon.abilities(&[
            Ability::siege(),
            when_enters(&create_tokens(you(), &KNIGHT, 1)),
        ]),
        Printed::BelenonWarAnthem.abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })]),
    ],
)
.creating(&[&KNIGHT]);
