// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Statuary
//! Land
//!
//! {T}: Add {C}.
//! {4}: This land becomes a 4/2 Golem artifact creature until end of turn. It's still a land.
// End of the generated card header.
// Provisional (unread b2244335f641, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadStatuary
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(2)),
                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                Modification::SetSubtype(Subtype::Golem),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
