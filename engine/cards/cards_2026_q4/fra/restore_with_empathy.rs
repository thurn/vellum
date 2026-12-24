// Generated from the card store by `just card header`: notes go below the end marker.
//! Restore with Empathy {2}{G}
//! Instant
//!
//! Return target permanent card from your graveyard to your hand. You gain 4 life.
// End of the generated card header.
// Provisional (unread b93e75fdc984, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestoreWithEmpathy
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 4)]))])
    .card();
