// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghitu Encampment
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
//! {1}{R}: This land becomes a 2/1 red Warrior creature with first strike until end of turn. It's
//! still a land. (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhituEncampment
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::SetColors(Colors::RED),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Warrior),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
