// Generated from the card store by `just card header`: notes go below the end marker.
//! Treetop Village
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {1}{G}: This land becomes a 3/3 green Ape creature with trample until end of turn. It's still a
//! land. (It can deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreetopVillage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::GREEN),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Ape),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
