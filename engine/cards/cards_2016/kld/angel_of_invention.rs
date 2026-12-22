// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of Invention {3}{W}{W}
//! Creature — Angel, 2/1
//!
//! Flying, vigilance, lifelink
//! Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless
//! Servo artifact creature tokens.)
//! Other creatures you control get +1/+1.
// End of the generated card header.
// Phase draft 1927579595cd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use crate::tokens::{SERVO, fabricate};

pub static CARD: CardDef = Printed::AngelOfInvention
    .keywords(
        Keywords::FLYING
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        fabricate(2),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card()
    .creating(&[&SERVO]);
