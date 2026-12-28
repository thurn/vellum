// Generated from the card store by `just card header`: notes go below the end marker.
//! Warbreak Trumpeter {R}
//! Creature — Goblin, 1/1
//!
//! Morph {X}{X}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, create X 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::WarbreakTrumpeter
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&create_tokens_arriving(
            you(),
            &GOBLIN,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{X}{X}{R}")))])
    .card()
    .creating(&[&GOBLIN]);
