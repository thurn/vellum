// Generated from the card store by `just card header`: notes go below the end marker.
//! Yore-Tiller Nephilim {W}{U}{B}{R}
//! Creature — Nephilim, 2/2
//!
//! Whenever this creature attacks, return target creature card from your graveyard to the
//! battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::YoreTillerNephilim
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Owned(&Players::You),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: true,
            linked: false,
            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
