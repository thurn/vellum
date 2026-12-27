// Generated from the card store by `just card header`: notes go below the end marker.
//! Bant Sojourners {1}{G}{W}{U}
//! Creature — Human Soldier, 2/4
//!
//! When you cycle this card and when this creature dies, you may create a 1/1 white Soldier
//! creature token.
//! Cycling {2}{W} ({2}{W}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bant Sojourners
static SOLDIER: CardDef = Token::SoldierToken.card();
static JOINED_EFFECT_1: Effect = may(you(), &create_tokens(you(), &SOLDIER, 1));

pub static CARD: CardDef = Printed::BantSojourners
    .abilities(&[
        Ability::when_cycled(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
        Ability::cycling(mana("{2}{W}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SOLDIER]);
