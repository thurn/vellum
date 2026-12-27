// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Colonnade
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {3}{W}{U}: Until end of turn, this land becomes a 4/4 white and blue Elemental creature with
//! flying and vigilance. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialColonnade
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{3}{W}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::FLYING.union(Keywords::VIGILANCE)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
