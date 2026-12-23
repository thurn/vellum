// Generated from the card store by `just card header`: notes go below the end marker.
//! Ice Magic {1}{U}
//! Instant
//!
//! Tiered (Choose one additional cost.)
//! • Blizzard — {0} — Return target creature to its owner's hand.
//! • Blizzara — {2} — Target creature's owner puts it on their choice of the top or bottom of their
//! library.
//! • Blizzaga — {5}{U} — Target creature's owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLIZZARD: Effect = return_to_hand(target());
const BLIZZARA: Effect = put_into_library(target(), LibraryPosition::TopOrBottom);
const BLIZZAGA: Effect = Effect::ShuffleInto {
    player: Players::OwnerOf(target()),
    cards: target(),
};

pub static CARD: CardDef = Printed::IceMagic
    .abilities(&[Ability::modal(&Modal::tiered(&[
        Mode::new(&BLIZZARD, &[TargetSpec::creature()]).costed(ManaCost::NONE, Some("Blizzard")),
        Mode::new(&BLIZZARA, &[TargetSpec::creature()]).costed(mana("{2}"), Some("Blizzara")),
        Mode::new(&BLIZZAGA, &[TargetSpec::creature()]).costed(mana("{5}{U}"), Some("Blizzaga")),
    ]))])
    .card();
