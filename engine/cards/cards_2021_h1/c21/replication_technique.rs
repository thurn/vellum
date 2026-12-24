// Generated from the card store by `just card header`: notes go below the end marker.
//! Replication Technique {4}{U}
//! Sorcery
//!
//! Demonstrate (When you cast this spell, you may copy it. If you do, choose an opponent to also
//! copy it. Players may choose new targets for their copies.)
//! Create a token that's a copy of target permanent you control.
// End of the generated card header.
// Provisional (unread 9526db492259, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReplicationTechnique
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&create_copy(you(), target())),
    ])
    .card();
