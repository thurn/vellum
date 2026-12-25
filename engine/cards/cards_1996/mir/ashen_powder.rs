// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashen Powder {2}{B}{B}
//! Sorcery
//!
//! Put target creature card from an opponent's graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (unread d5989ca874f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AshenPowder
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Owned(&Players::EachOpponent),
            ]),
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
