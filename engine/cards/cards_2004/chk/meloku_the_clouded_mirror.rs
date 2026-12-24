// Generated from the card store by `just card header`: notes go below the end marker.
//! Meloku the Clouded Mirror {4}{U}
//! Legendary Creature — Moonfolk Wizard, 2/4
//!
//! Flying
//! {1}, Return a land you control to its owner's hand: Create a 1/1 blue Illusion creature token
//! with flying.
// End of the generated card header.
// Provisional (unread 3796dab4a392, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Meloku the Clouded Mirror
static ILLUSION: CardDef = Token::IllusionToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::MelokuTheCloudedMirror
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .effect(&create_tokens(you(), &ILLUSION, 1))])
    .card()
    .creating(&[&ILLUSION]);
