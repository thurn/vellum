// Generated from the card store by `just card header`: notes go below the end marker.
//! Caprichrome {3}{W}
//! Artifact Creature — Goat, 2/2
//!
//! Flash
//! Vigilance
//! Devour artifact 1 (As this creature enters, you may sacrifice any number of artifacts. It enters
//! with that many +1/+1 counters on it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ARTIFACTS: Filter = Filter::Types(Types::ARTIFACT);
static DEVOUR_ARTIFACT: Replacement = Replacement::devour(1, &ARTIFACTS);

pub static CARD: CardDef = Printed::Caprichrome
    .keywords(Keywords::FLASH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::devour_filtered(&DEVOUR_ARTIFACT)])
    .card();
