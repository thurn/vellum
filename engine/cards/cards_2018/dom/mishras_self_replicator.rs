// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Self-Replicator {5}
//! Artifact Creature — Assembly-Worker, 2/2
//!
//! Whenever you cast a historic spell, you may pay {1}. If you do, create a token that's a copy of
//! this creature. (Artifacts, legendaries, and Sagas are historic.)
// End of the generated card header.
// Provisional (unread a950d1018200, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasSelfReplicator
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Historic)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_copy(you(), this())),
        ])),
    ])
    .card();
