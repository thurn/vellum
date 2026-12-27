// Generated from the card store by `just card header`: notes go below the end marker.
//! Hissing Quagmire
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {G}.
//! {1}{B}{G}: Until end of turn, this land becomes a 2/2 black and green Elemental creature with
//! deathtouch. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HissingQuagmire
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::BLACK.union(Colors::GREEN)),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
