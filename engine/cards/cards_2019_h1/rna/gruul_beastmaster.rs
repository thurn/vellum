// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Beastmaster {3}{G}
//! Creature — Human Shaman, 2/2
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! Whenever this creature attacks, another target creature you control gets +X/+0 until end of
//! turn, where X is this creature's power.
// End of the generated card header.
// Phase draft 6dc1f51c22b4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulBeastmaster
    .abilities(&[
        Ability::riot(),
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
