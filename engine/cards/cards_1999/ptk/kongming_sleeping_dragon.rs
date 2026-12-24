// Generated from the card store by `just card header`: notes go below the end marker.
//! Kongming, "Sleeping Dragon" {2}{W}{W}
//! Legendary Creature — Human Advisor, 2/2
//!
//! Other creatures you control get +1/+1.
// End of the generated card header.
// Provisional (unread 32e26c241c1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KongmingSleepingDragon
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
