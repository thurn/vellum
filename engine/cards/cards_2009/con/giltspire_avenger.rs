// Generated from the card store by `just card header`: notes go below the end marker.
//! Giltspire Avenger {G}{W}{U}
//! Creature — Human Soldier, 2/2
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {T}: Destroy target creature that dealt damage to you this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltspireAvenger
    .abilities(&[
        Ability::exalted(),
        Ability::activated(Cost::TAP)
            .targeting(&[TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::DealtDamageToYouThisTurn,
            ]))])
            .effect(&destroy(target())),
    ])
    .card();
