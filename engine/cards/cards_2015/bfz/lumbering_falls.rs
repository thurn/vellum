// Generated from the card store by `just card header`: notes go below the end marker.
//! Lumbering Falls
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G} or {U}.
//! {2}{G}{U}: Until end of turn, this land becomes a 3/3 green and blue Elemental creature with
//! hexproof. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LumberingFalls
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{G}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::HEXPROOF),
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
