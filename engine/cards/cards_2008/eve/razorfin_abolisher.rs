// Generated from the card store by `just card header`: notes go below the end marker.
//! Razorfin Abolisher {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! {1}{U}, {T}: Return target creature with a counter on it to its owner's hand.
// End of the generated card header.
// Provisional (unread 9460115c8f4c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazorfinAbolisher
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
