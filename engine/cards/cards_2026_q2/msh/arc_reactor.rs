// Generated from the card store by `just card header`: notes go below the end marker.
//! Arc Reactor {5}
//! Artifact
//!
//! Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done
//! activating mana abilities pays for {1}.)
//! This artifact enters tapped.
//! {T}: Add {C}{C}{C}.
// End of the generated card header.
// Provisional (unread 70f12702f1dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcReactor
    .keywords(Keywords::IMPROVISE)
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)),
    ])
    .card();
