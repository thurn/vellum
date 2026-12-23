// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Lord Azula {1}{U}{B}{R}
//! Legendary Creature — Human Noble, 4/4
//!
//! Firebending 2 (Whenever this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! Whenever you cast a spell while Fire Lord Azula is attacking, copy that spell. You may choose
//! new targets for the copy. (A copy of a permanent spell becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireLordAzula
    .abilities(&[
        firebending(2),
        Trigger::casts(Players::You, Filter::Any)
            .while_(&Condition::Is(this(), Filter::Attacking))
            .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();
