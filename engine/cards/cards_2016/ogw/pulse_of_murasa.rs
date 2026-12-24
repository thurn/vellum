// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulse of Murasa {2}{G}
//! Instant
//!
//! Return target creature or land card from a graveyard to its owner's hand. You gain 6 life.
// End of the generated card header.
// Provisional (unread 63124b223354, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulseOfMurasa
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), gain_life(you(), 6)]))])
    .card();
