// Generated from the card store by `just card header`: notes go below the end marker.
//! Hymn of Rebirth {3}{G}{W}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread 49ca3145ec96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::HymnOfRebirth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(you()),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
