// Generated from the card store by `just card header`: notes go below the end marker.
//! Zookeeper Mechan {1}{R}
//! Artifact Creature — Robot, 1/3
//!
//! {T}: Add {R}.
//! {6}{R}: Target creature you control gets +4/+0 until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (oracle-gap, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZookeeperMechan
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::activated(Cost::mana(mana("{6}{R}")))
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
