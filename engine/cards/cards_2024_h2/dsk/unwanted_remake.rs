// Generated from the card store by `just card header`: notes go below the end marker.
//! Unwanted Remake {W}
//! Instant
//!
//! Destroy target creature. Its controller manifests dread. (That player looks at the top two cards
//! of their library, then puts one onto the battlefield face down as a 2/2 creature and the other
//! into their graveyard. If it's a creature card, it can be turned face up any time for its mana
//! cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnwantedRemake
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            manifest_dread(controller_of(target())),
        ]))])
    .card();
