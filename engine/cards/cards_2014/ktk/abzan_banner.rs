// Generated from the card store by `just card header`: notes go below the end marker.
//! Abzan Banner {3}
//! Artifact
//!
//! {T}: Add {W}, {B}, or {G}.
//! {W}{B}{G}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Phase draft 7f1d073cc070: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbzanBanner
    .abilities(&[
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_0101,
            amount: 1,
        }),
        Ability::activated(Cost::of(
            mana("{W}{B}{G}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
