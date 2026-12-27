// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent Elemental {4}{U}
//! Creature — Elemental, 3/5
//!
//! Flying
//! Whenever this creature attacks, tap all creatures defending player controls.
//! {3}{B/G}{B/G}: Put this card from exile onto the battlefield tapped. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TorrentElemental
    .keywords(Keywords::FLYING)
    .abilities(&[
        whenever_attacks(&Effect::Tap(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ])))),
        Ability::activated(Cost::mana(mana("{3}{B/G}{B/G}")))
            .in_zones(ZoneSet::EXILE)
            .as_a_sorcery()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
