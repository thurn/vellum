// Generated from the card store by `just card header`: notes go below the end marker.
//! All-Fates Stalker {3}{W}
//! Creature — Drix Assassin, 2/3
//!
//! When this creature enters, exile up to one target non-Assassin creature until this creature
//! leaves the battlefield.
//! Warp {1}{W} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllFatesStalker
    .abilities(&[
        when_enters(&exile_until_this_leaves(target())).target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Assassin))]),
        )),
    ])
    .casting(&[CastingOption::Warp(mana("{1}{W}"))])
    .card();
