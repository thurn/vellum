// Generated from the card store by `just card header`: notes go below the end marker.
//! Brood Butcher {3}{B}{G}
//! Creature — Eldrazi Drone, 3/3
//!
//! Devoid (This card has no color.)
//! When this creature enters, create a 1/1 colorless Eldrazi Scion creature token. It has
//! "Sacrifice this token: Add {C}."
//! {B}{G}, Sacrifice a creature: Target creature gets -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread ce9f7992f9ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::BroodButcher
    .keywords(Keywords::DEVOID)
    .abilities(&[
        when_enters(&create_tokens(you(), &ELDRAZI_SCION, 1)),
        Ability::activated(Cost::of(
            mana("{B}{G}"),
            &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ELDRAZI_SCION]);
