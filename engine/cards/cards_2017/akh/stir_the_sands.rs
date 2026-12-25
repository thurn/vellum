// Generated from the card store by `just card header`: notes go below the end marker.
//! Stir the Sands {4}{B}{B}
//! Sorcery
//!
//! Create three 2/2 black Zombie creature tokens.
//! Cycling {3}{B} ({3}{B}, Discard this card: Draw a card.)
//! When you cycle this card, create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread 4cc74e05678d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stir the Sands
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::StirTheSands
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &ZOMBIE, 3)),
        Ability::cycling(mana("{3}{B}")),
        Ability::when_cycled(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);
