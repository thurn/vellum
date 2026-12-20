// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightscape Master {2}{B}{B}
//! Creature — Zombie Wizard, 2/2
//!
//! {U}{U}, {T}: Return target creature to its owner's hand.
//! {R}{R}, {T}: This creature deals 2 damage to target creature.
// End of the generated card header.
// Phase draft 4cac1a060f1a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightscapeMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&return_to_hand(target())),
        Ability::activated(Cost::of(mana("{R}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
