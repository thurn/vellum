// Generated from the card store by `just card header`: notes go below the end marker.
//! Illusionary Informant {1}{U}
//! Creature — Bird Illusion, 1/3
//!
//! Draft this card face up.
//! During the draft, you may turn this card face down. If you do, look at the next card drafted by
//! a player of your choice.
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllusionaryInformant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::drafting(&Drafting::FaceUp),
        Ability::drafting(&Drafting::TurnDownToLookAtNext),
    ])
    .wordings(&[Wording::of(1).before_keywords()])
    .card();
