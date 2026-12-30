// Generated from the card store by `just card header`: notes go below the end marker.
//! Susan Foreman {1}{G}
//! Legendary Creature — Time Lord, 1/1
//!
//! If you would planeswalk, instead look at the top two cards of your planar deck, put one on the
//! bottom of your planar deck and the other on top, then planeswalk.
//! {T}: Add {G}.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SusanForeman
    .abilities(&[
        Ability::replacing(&Replacement::ORDER_PLANAR_TOP_TWO),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
