// Generated from the card store by `just card header`: notes go below the end marker.
//! Silverquill Silencer {W}{B}
//! Creature — Human Cleric, 3/2
//!
//! As this creature enters, choose a nonland card name.
//! Whenever an opponent casts a spell with the chosen name, they lose 3 life and you draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverquillSilencer
    .abilities(&[
        Ability::replacing(&Replacement::choose_name_as_enters_among(&nonland())),
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Chosen(ChosenKind::CardName),
        ))
        .effect(&sequence(&[
            lose_life(Players::ThatPlayer, 3),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
