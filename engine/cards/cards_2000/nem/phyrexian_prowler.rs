// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Prowler {3}{B}
//! Creature — Phyrexian Zombie Mercenary, 3/3
//!
//! Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! Remove a fade counter from this creature: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 43313002095c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::PhyrexianProwler
        .abilities(&[
            Ability::fading(3),
            Ability::fading_upkeep(),
            Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Fade)])).effect(
                &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
            ),
        ])
        .card();
