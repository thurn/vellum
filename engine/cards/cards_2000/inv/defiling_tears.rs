// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiling Tears {2}{B}
//! Instant
//!
//! Until end of turn, target creature becomes black, gets +1/-1, and gains "{B}: Regenerate this
//! creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefilingTears
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[
                Modification::SetColors(Colors::BLACK),
                Modification::ModifyPt(1, -1),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        ))])
    .grants(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();
