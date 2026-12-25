// Generated from the card store by `just card header`: notes go below the end marker.
//! Diligent Excavator {1}{U}
//! Creature — Human Artificer, 1/3
//!
//! Whenever you cast a historic spell, target player mills two cards. (Artifacts, legendaries, and
//! Sagas are historic.)
// End of the generated card header.
// Provisional (unread 19680245a67c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiligentExcavator
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
    ])
    .card();
