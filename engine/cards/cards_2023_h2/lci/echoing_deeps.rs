// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Deeps
//! Land — Cave
//!
//! You may have this land enter tapped as a copy of any land card in a graveyard, except it's a
//! Cave in addition to its other types.
//! {T}: Add {C}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingDeeps
    .abilities(&[
        Ability::replacing(&Replacement::enter_tapped_as_copy_of_card(
            &Filter::Types(Types::LAND),
            Some(ExceptIx::new(0)),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
    ])
    .excepts(&[CopyException(&[CopyChange::AddSubtype(Subtype::Cave)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
