// Generated from the card store by `just card header`: notes go below the end marker.
//! Echo Tracer {2}{U}
//! Creature — Human Wizard, 2/2
//!
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 22eefa9ac523, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoTracer
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
