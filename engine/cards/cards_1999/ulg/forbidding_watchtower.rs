// Generated from the card store by `just card header`: notes go below the end marker.
//! Forbidding Watchtower
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W}.
//! {1}{W}: This land becomes a 1/5 white Soldier creature until end of turn. It's still a land.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ForbiddingWatchtower
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(5)),
                Modification::SetColors(Colors::WHITE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Soldier),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
