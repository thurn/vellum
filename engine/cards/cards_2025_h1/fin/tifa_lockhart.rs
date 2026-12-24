// Generated from the card store by `just card header`: notes go below the end marker.
//! Tifa Lockhart {1}{G}
//! Legendary Creature — Human Monk, 1/2
//!
//! Trample
//! Landfall — Whenever a land you control enters, double Tifa Lockhart's power until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TifaLockhart
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    // CR 701.10c: a power below 0 gets -X/-0, X being how far below. An amount is never
    // negative, so each change does nothing when the other applies.
    .effect(&modify(
        this(),
        &[
            Modification::plus_pt_by(&Amount::Power(this()), &Amount::Fixed(0)),
            Modification::minus_pt_by(
                &Amount::Difference(&Amount::Fixed(0), &Amount::Power(this())),
                &Amount::Fixed(0),
            ),
        ],
        Duration::EndOfTurn,
    ))
    .landfall()])
    .card();
