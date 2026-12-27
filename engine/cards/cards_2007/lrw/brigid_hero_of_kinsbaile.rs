// Generated from the card store by `just card header`: notes go below the end marker.
//! Brigid, Hero of Kinsbaile {2}{W}{W}
//! Legendary Creature — Kithkin Archer, 2/3
//!
//! First strike
//! {T}: Brigid deals 2 damage to each attacking or blocking creature target player controls.
// End of the generated card header.
// Provisional (unread 5d450853271b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrigidHeroOfKinsbaile
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents_controlled_by(
                &target_player(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            )),
            amount: Amount::Fixed(2),
        })])
    .card();
