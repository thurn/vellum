// Generated from the card store by `just card header`: notes go below the end marker.
//! Blasphemous Edict {3}{B}{B}
//! Sorcery
//!
//! You may pay {B} rather than pay this spell's mana cost if there are thirteen or more creatures
//! on the battlefield.
//! Each player sacrifices thirteen creatures of their choice.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIRTEEN_CREATURES: Condition = Condition::Compare(
    Amount::Count(&permanents(creature())),
    Comparison::AtLeast,
    Amount::Fixed(13),
);

pub static CARD: CardDef = Printed::BlasphemousEdict
    .casting(&[CastingOption::Alternative {
        condition: Some(&THIRTEEN_CREATURES),
        cost: mana("{B}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&sacrifice_chosen(each_player(), creature(), 13))])
    .card();
