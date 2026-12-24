// Generated from the card store by `just card header`: notes go below the end marker.
//! Shivan Meteor {3}{R}{R}
//! Sorcery
//!
//! Shivan Meteor deals 13 damage to target creature.
//! Suspend 2—{1}{R}{R} (Rather than cast this card from your hand, you may pay {1}{R}{R} and exile
//! it with two time counters on it. At the beginning of your upkeep, remove a time counter. When
//! the last is removed, you may cast it without paying its mana cost.)
// End of the generated card header.
// Provisional (unread 23ea63b8e821, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShivanMeteor
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(13),
            }),
        Ability::suspend(2, mana("{1}{R}{R}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
    ])
    .card();
