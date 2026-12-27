// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Vent
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {B}.
//! {1}{W}{B}: Until end of turn, this land becomes a 2/3 white and black Elemental creature with
//! lifelink. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingVent
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0101,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{W}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLACK)),
                Modification::AddKeywords(Keywords::LIFELINK),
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
