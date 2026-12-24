// Generated from the card store by `just card header`: notes go below the end marker.
//! Allied Assault {2}{W}
//! Instant
//!
//! Up to two target creatures each get +X/+X until end of turn, where X is the number of creatures
//! in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread ff7e057478c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlliedAssault
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Party(Players::You),
                &Amount::Party(Players::You),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
