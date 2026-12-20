// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Howler {3}{B}
//! Creature — Zombie Wolf, 2/2
//!
//! Pay 1 life: This creature gets +2/-1 until end of turn.
// End of the generated card header.
// Phase draft a81d1c412e66: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionHowler
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Life(1)])).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
