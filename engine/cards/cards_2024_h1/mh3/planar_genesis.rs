// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Genesis {G}{U}
//! Instant
//!
//! Look at the top four cards of your library. You may put a land card from among them onto the
//! battlefield tapped. If you don't, put a card from among them into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};
static ONE: Choose = Choose::into_hand(1);

pub static CARD: CardDef = Printed::PlanarGenesis
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::ChooseElse(&LAND, &ONE),
        LibraryOrder::Random,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
