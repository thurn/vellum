// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault {R}
//! Sorcery
//!
//! Assault deals 2 damage to any target.
//!
//! Battery {3}{G}
//! Sorcery
//!
//! Create a 3/3 green Elephant creature token.
// End of the generated card header.
// Phase draft 5e2438ad6392: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Assault // Battery
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::AssaultBattery,
    PrintedShape::Assault,
    &[
        Printed::Assault.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2))]),
        Printed::Battery.abilities(&[Ability::spell().effect(&create_tokens(you(), &ELEPHANT, 1))]),
    ],
)
.creating(&[&ELEPHANT]);
