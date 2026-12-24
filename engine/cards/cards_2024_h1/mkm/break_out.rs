// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Out {R}{G}
//! Sorcery
//!
//! Look at the top six cards of your library. You may reveal a creature card from among them. If
//! that card has mana value 2 or less, you may put it onto the battlefield and it gains haste until
//! end of turn. If you didn't put the revealed card onto the battlefield this way, put it into your
//! hand. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static REVEALED_CREATURE: Choose = Choose {
    count: 1,
    up_to: true,
    filter: creature(),
    to: PutTo::BattlefieldOrHandIf {
        mana_value_at_most: 2,
        haste: true,
    },
    different: None,
};

pub static CARD: CardDef = Printed::BreakOut
    .abilities(&[Ability::spell().effect(&dig_choose(
        you(),
        6,
        &REVEALED_CREATURE,
        LibraryRest::Bottom(LibraryOrder::Random),
    ))])
    .card();
