// Generated from the card store by `just card header`: notes go below the end marker.
//! Yotian Frontliner {1}
//! Artifact Creature — Soldier, 1/1
//!
//! Whenever this creature attacks, another target creature you control gets +1/+1 until end of
//! turn.
//! Unearth {W} ({W}: Return this card from your graveyard to the battlefield. It gains haste. Exile
//! it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a
//! sorcery.)
// End of the generated card header.
// Phase draft 43316328a700: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YotianFrontliner
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        Ability::unearth(mana("{W}"), 2),
        Ability::unearth_exile(),
    ])
    .card();
