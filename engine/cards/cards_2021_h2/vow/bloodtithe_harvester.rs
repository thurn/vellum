// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodtithe Harvester {B}{R}
//! Creature — Vampire, 3/2
//!
//! When this creature enters, create a Blood token. (It's an artifact with "{1}, {T}, Discard a
//! card, Sacrifice this token: Draw a card.")
//! {T}, Sacrifice this creature: Target creature gets -X/-X until end of turn, where X is twice the
//! number of Blood tokens you control. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread 89a70e27d840, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

pub static CARD: CardDef = Printed::BloodtitheHarvester
    .abilities(&[
        when_enters(&create_tokens(you(), &BLOOD, 1)),
        Ability::activated(tap_and_sacrifice())
            .as_a_sorcery()
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Blood),
                            Filter::Whose(&Players::You),
                            Filter::Token,
                        ]))),
                    ),
                    &Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Subtype(Subtype::Blood),
                            Filter::Whose(&Players::You),
                            Filter::Token,
                        ]))),
                    ),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&BLOOD]);
