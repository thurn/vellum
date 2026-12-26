// Generated from the card store by `just card header`: notes go below the end marker.
//! Practiced Tactics {W}
//! Instant
//!
//! Choose target attacking or blocking creature. Practiced Tactics deals damage to that creature
//! equal to twice the number of creatures in your party. (Your party consists of up to one each of
//! Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PracticedTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
        ])))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Times(2, &Amount::Party(Players::You)),
        })])
    .card();
