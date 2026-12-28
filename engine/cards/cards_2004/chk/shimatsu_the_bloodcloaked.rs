// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimatsu the Bloodcloaked {3}{R}
//! Legendary Creature — Demon Spirit, 0/0
//!
//! As Shimatsu enters, sacrifice any number of permanents. Shimatsu enters with that many +1/+1
//! counters on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANY_PERMANENT: Filter = Filter::Any;
static SACRIFICE_PERMANENTS: Replacement = Replacement::devour(1, &ANY_PERMANENT);

pub static CARD: CardDef = Printed::ShimatsuTheBloodcloaked
    .abilities(&[Ability::devour_filtered(&SACRIFICE_PERMANENTS)])
    .card();
