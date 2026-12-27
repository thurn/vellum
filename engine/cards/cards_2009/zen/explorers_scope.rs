// Generated from the card store by `just card header`: notes go below the end marker.
//! Explorer's Scope {1}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, look at the top card of your library. If it's a land card,
//! you may put it onto the battlefield tapped.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MAY_PUT_LAND: Choose = Choose {
    count: 1,
    up_to: true,
    filter: Filter::Types(Types::LAND),
    to: PutTo::Battlefield { tapped: true },
    different: None,
};

pub static CARD: CardDef = Printed::ExplorersScope
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&dig_choose(you(), 1, &MAY_PUT_LAND, LibraryRest::Top)),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
