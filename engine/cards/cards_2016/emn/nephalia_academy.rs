// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephalia Academy
//! Land
//!
//! If a spell or ability an opponent controls causes you to discard a card, you may reveal that
//! card and put it on top of your library instead of putting it anywhere else.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NephaliaAcademy
    .abilities(&[
        Ability::replacing(&Replacement::DISCARDED_TO_LIBRARY_TOP),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .card();
