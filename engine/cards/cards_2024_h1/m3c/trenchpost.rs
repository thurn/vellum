// Generated from the card store by `just card header`: notes go below the end marker.
//! Trenchpost
//! Land — Locus
//!
//! {T}: Add {C}.
//! {3}, {T}: Target player mills a card for each Locus you control.
// End of the generated card header.
// Phase draft 193eb3b26a36: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Trenchpost
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Locus),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();
