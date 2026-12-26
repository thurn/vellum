// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruthless Ripper {B}
//! Creature — Human Assassin, 1/1
//!
//! Deathtouch
//! Morph—Reveal a black card in your hand. (You may cast this card face down as a 2/2 creature for
//! {3}. Turn it face up any time for its morph cost.)
//! When this creature is turned face up, target player loses 2 life.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuthlessRipper
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 2))])
    .casting(&[CastingOption::Morph(Cost::part(&CostPart::reveal(
        Filter::Colors(Colors::BLACK),
    )))])
    .card();
