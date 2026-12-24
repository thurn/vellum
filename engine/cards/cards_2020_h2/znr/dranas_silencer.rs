// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana's Silencer {5}{B}
//! Creature — Vampire Rogue, 3/2
//!
//! When this creature enters, target creature an opponent controls gets -X/-X until end of turn,
//! where X is the number of creatures in your party. (Your party consists of up to one each of
//! Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (unread 19feb624b9ea, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DranasSilencer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::minus_pt_by(
                &Amount::Party(Players::You),
                &Amount::Party(Players::You),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
