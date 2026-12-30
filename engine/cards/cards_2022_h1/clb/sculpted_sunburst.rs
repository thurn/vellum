// Generated from the card store by `just card header`: notes go below the end marker.
//! Sculpted Sunburst {3}{W}{W}
//! Sorcery
//!
//! Choose a creature you control, then each opponent chooses a creature they control with equal or
//! lesser power. If you chose a creature this way, exile each creature not chosen by any player
//! this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SculptedSunburst
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_no_stronger(creature()),
        if_then(
            Condition::Did,
            &exile(except_those(&permanents(creature()))),
        ),
    ]))])
    .card();
