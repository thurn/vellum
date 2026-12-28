// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Kite {3}{U}
//! Creature — Bird, 2/2
//!
//! Flying
//! Whenever this creature deals combat damage to a creature, tap that creature. That creature
//! doesn't untap during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercurialKite
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(Objects::TriggeredOn),
            skip_next_untap(Objects::TriggeredOn),
        ])),
    ])
    .card();
