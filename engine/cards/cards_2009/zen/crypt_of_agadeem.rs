// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt of Agadeem
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
//! {2}, {T}: Add {B} for each black creature card in your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptOfAgadeem
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::mana_of(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            &[Term::counted(
                ManaColor::Black,
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Colors(Colors::BLACK),
                    ]),
                )),
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
