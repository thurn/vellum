// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Eye Savants {1}{U}
//! Creature — Human Wizard, 0/6
//!
//! Morph—Reveal a blue card in your hand. (You may cast this card face down as a 2/2 creature for
//! {3}. Turn it face up any time for its morph cost.)
//! When this creature is turned face up, look at target opponent's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsEyeSavants
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::opponent())
        .effect(&look_at(you(), hand_of(&target_player())))])
    .casting(&[CastingOption::Morph(Cost::part(&CostPart::reveal(
        Filter::Colors(Colors::BLUE),
    )))])
    .card();
