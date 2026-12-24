// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidewater Minion {3}{U}{U}
//! Creature — Elemental Minion, 4/4
//!
//! Defender (This creature can't attack.)
//! {4}: This creature loses defender until end of turn.
//! {T}: Untap target permanent.
// End of the generated card header.
// Provisional (unread 9a1b6f5ab184, rulings, ui): `just set debt` says what is left to settle.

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
