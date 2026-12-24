// Generated from the card store by `just card header`: notes go below the end marker.
//! Meria's Outrider {4}{R}
//! Creature — Elf Archer, 4/4
//!
//! Reach
//! Domain — When this creature enters, it deals damage to each opponent equal to the number of
//! basic land types among lands you control.
// End of the generated card header.
// Phase draft 737506c92deb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeriasOutrider
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .domain()
        .recipient_first()
        .effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Distinct(
                Quality::BasicLandType,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        })])
    .card();
