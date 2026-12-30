// Generated from the card store by `just card header`: notes go below the end marker.
//! Campfire {1}
//! Artifact
//!
//! {1}, {T}: You gain 2 life.
//! {2}, {T}, Exile this artifact: Put all commanders you own from the command zone and from your
//! graveyard into your hand. Then shuffle your graveyard into your library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Campfire
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&gain_life(you(), 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::EXILE])).effect(
            &sequence(&[
                return_to_hand(COMMANDERS_IN_COMMAND_ZONE_OR_GRAVEYARD),
                shuffle_into(you(), graveyard_of(&Players::You)),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::StopThen])])
    .card();
