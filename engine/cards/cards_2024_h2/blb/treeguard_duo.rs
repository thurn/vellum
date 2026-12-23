// Generated from the card store by `just card header`: notes go below the end marker.
//! Treeguard Duo {3}{G}
//! Creature — Frog Rabbit, 3/4
//!
//! When this creature enters, until end of turn, target creature you control gains vigilance and
//! gets +X/+X, where X is the number of creatures you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The number of creatures you control.
static CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));

pub static CARD: CardDef = Printed::TreeguardDuo
    .abilities(&[when_enters(&modify(
        target(),
        &[
            Modification::AddKeywords(Keywords::VIGILANCE),
            Modification::pt_by(&CREATURES, &CREATURES, PtSigns::Plus),
        ],
        Duration::EndOfTurn,
    ))
    .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))])
    .card();
