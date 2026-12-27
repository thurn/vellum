// Generated from the card store by `just card header`: notes go below the end marker.
//! Earthbrawn {1}{G}
//! Instant
//!
//! Target creature gets +3/+3 until end of turn.
//! Reinforce 1—{1}{G} ({1}{G}, Discard this card: Put a +1/+1 counter on target creature.)
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Earthbrawn
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
        Ability::reinforce(1, mana("{1}{G}")),
    ])
    .card();
