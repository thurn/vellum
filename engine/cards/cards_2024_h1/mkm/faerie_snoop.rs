// Generated from the card store by `just card header`: notes go below the end marker.
//! Faerie Snoop {1}{U}{B}
//! Creature — Faerie Detective, 1/4
//!
//! Flying
//! Disguise {1}{U/B}{U/B} (You may cast this card face down for {3} as a 2/2 creature with ward
//! {2}. Turn it face up any time for its disguise cost.)
//! When this creature is turned face up, look at the top two cards of your library. Put one into
//! your hand and the other into your graveyard.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FaerieSnoop
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::TURNED_FACE_UP).effect(&dig_choose(
            you(),
            2,
            &Choose {
                count: 1,
                up_to: false,
                filter: Filter::Any,
                to: PutTo::Hand { reveal: false },
                different: None,
            },
            LibraryRest::Graveyard,
        )),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{1}{U/B}{U/B}")))])
    .card();
