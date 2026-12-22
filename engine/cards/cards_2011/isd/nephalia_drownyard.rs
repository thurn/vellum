// Generated from the card store by `just card header`: notes go below the end marker.
//! Nephalia Drownyard
//! Land
//!
//! {T}: Add {C}.
//! {1}{U}{B}, {T}: Target player mills three cards.
// End of the generated card header.
// Phase draft ec03225cc7e9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NephaliaDrownyard
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}{U}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
    ])
    .card();
