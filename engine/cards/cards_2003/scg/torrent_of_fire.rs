// Generated from the card store by `just card header`: notes go below the end marker.
//! Torrent of Fire {3}{R}{R}
//! Sorcery
//!
//! Torrent of Fire deals damage to any target equal to the greatest mana value among permanents you
//! control.
// End of the generated card header.
// Provisional (unread 18eec6e99162, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::TorrentOfFire
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Greatest(Stat::ManaValue, &permanents(Filter::Whose(&Players::You))),
        })])
    .card();
