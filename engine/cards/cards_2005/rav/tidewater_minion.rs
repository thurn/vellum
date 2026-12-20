// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidewater Minion {3}{U}{U}
//! Creature — Elemental Minion, 4/4
//!
//! Defender (This creature can't attack.)
//! {4}: This creature loses defender until end of turn.
//! {T}: Untap target permanent.
// End of the generated card header.
// Phase draft 9a1b6f5ab184: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidewaterMinion
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[Modification::LoseKeywords(Keywords::DEFENDER)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&Effect::Untap(target())),
    ])
    .card();
