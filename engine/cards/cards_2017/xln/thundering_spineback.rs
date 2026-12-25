// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Spineback {5}{G}{G}
//! Creature — Dinosaur, 5/5
//!
//! Other Dinosaurs you control get +1/+1.
//! {5}{G}: Create a 3/3 green Dinosaur creature token with trample. (It can deal excess combat
//! damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread b9ba11fbd747, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thundering Spineback
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::ThunderingSpineback
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{5}{G}"))).effect(&create_tokens(you(), &DINOSAUR, 1)),
    ])
    .card()
    .creating(&[&DINOSAUR]);
