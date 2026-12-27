// Generated from the card store by `just card header`: notes go below the end marker.
//! Mayael the Anima {R}{G}{W}
//! Legendary Creature — Elf Shaman, 2/3
//!
//! {3}{R}{G}{W}, {T}: Look at the top five cards of your library. You may put a creature card with
//! power 5 or greater from among them onto the battlefield. Put the rest on the bottom of your
//! library in any order.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MayaelTheAnima
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{R}{G}{W}"), &[CostPart::TAP])).effect(&dig_choose(
            you(),
            5,
            &Choose {
                count: 1,
                up_to: true,
                filter: Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Any),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
