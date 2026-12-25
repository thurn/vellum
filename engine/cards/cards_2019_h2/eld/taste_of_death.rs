// Generated from the card store by `just card header`: notes go below the end marker.
//! Taste of Death {4}{B}{B}
//! Sorcery
//!
//! Each player sacrifices three creatures of their choice. You create three Food tokens. (They're
//! artifacts with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread 7d119b92dff0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::TasteOfDeath
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 3),
        create_tokens(you(), &FOOD, 3),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&FOOD]);
