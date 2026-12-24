// Generated from the card store by `just card header`: notes go below the end marker.
//! Bituminous Blast {3}{B}{R}
//! Instant
//!
//! Cascade (When you cast this spell, exile cards from the top of your library until you exile a
//! nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards
//! on the bottom in a random order.)
//! Bituminous Blast deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread 4b94a0522c96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BituminousBlast
    .abilities(&[
        Ability::cascade(),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
