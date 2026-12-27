// Generated from the card store by `just card header`: notes go below the end marker.
//! Needle Spires
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
//! {2}{R}{W}: Until end of turn, this land becomes a 2/1 red and white Elemental creature with
//! double strike. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeedleSpires
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{R}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::SetColors(Colors::RED.union(Colors::WHITE)),
                Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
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
