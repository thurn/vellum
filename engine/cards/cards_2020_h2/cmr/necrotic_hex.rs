// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrotic Hex {6}{B}
//! Sorcery
//!
//! Each player sacrifices six creatures of their choice. You create six tapped 2/2 black Zombie
//! creature tokens.
// End of the generated card header.
// Provisional (unread b697c7f9dde3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Necrotic Hex
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::NecroticHex
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 6),
        create_tapped_tokens(you(), &ZOMBIE, 6),
    ]))])
    .wordings(&[Wording::of(0).says_you()])
    .card()
    .creating(&[&ZOMBIE]);
