// Generated from the card store by `just card header`: notes go below the end marker.
//! Regisaur Alpha {3}{R}{G}
//! Creature — Dinosaur, 4/4
//!
//! Other Dinosaurs you control have haste.
//! When this creature enters, create a 3/3 green Dinosaur creature token with trample.
// End of the generated card header.
// Provisional (unread f83bb1104b0f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Regisaur Alpha
static DINOSAUR: CardDef = Token::DinosaurToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::RegisaurAlpha
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        when_enters(&create_tokens(you(), &DINOSAUR, 1)),
    ])
    .card()
    .creating(&[&DINOSAUR]);
