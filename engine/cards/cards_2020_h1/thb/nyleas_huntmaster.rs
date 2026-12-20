// Generated from the card store by `just card header`: notes go below the end marker.
//! Nylea's Huntmaster {3}{G}
//! Creature — Centaur Shaman, 4/3
//!
//! When this creature enters, target creature you control gets +X/+0 until end of turn, where X is
//! your devotion to green. (Each {G} in the mana costs of permanents you control counts toward your
//! devotion to green.)
// End of the generated card header.
// Phase draft 21d0e6ed2d2f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NyleasHuntmaster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(
                &Amount::Devotion {
                    players: Players::You,
                    colors: Colors::GREEN,
                },
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        ))])
    .card();
