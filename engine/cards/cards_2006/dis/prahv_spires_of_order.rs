// Generated from the card store by `just card header`: notes go below the end marker.
//! Prahv, Spires of Order
//! Land
//!
//! {T}: Add {C}.
//! {4}{W}{U}, {T}: Prevent all damage a source of your choice would deal this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrahvSpiresOfOrder
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{4}{W}{U}"), &[CostPart::TAP])).effect(
            &prevent_all_from_chosen_source(Recipients::Both(
                Players::EachPlayer,
                Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Any,
                },
            )),
        ),
    ])
    .card();
