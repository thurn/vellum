// Generated from the card store by `just card header`: notes go below the end marker.
//! Ponyback Brigade {3}{R}{W}{B}
//! Creature — Goblin Warrior, 2/2
//!
//! When this creature enters or is turned face up, create three 1/1 red Goblin creature tokens.
//! Morph {2}{R}{W}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up
//! any time for its morph cost.)
// End of the generated card header.
// Provisional (unread 0d557aa653a1, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ponyback Brigade
static GOBLIN: CardDef = Token::GoblinToken.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &GOBLIN, 3);

pub static CARD: CardDef = Printed::PonybackBrigade
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{R}{W}{B}")))])
    .card()
    .creating(&[&GOBLIN]);
