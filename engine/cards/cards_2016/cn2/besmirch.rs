// Generated from the card store by `just card header`: notes go below the end marker.
//! Besmirch {1}{R}{R}
//! Sorcery
//!
//! Until end of turn, gain control of target creature and it gains haste. Untap and goad that
//! creature. (Until your next turn, that creature attacks each combat if able and attacks a player
//! other than you if able.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Besmirch
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            Effect::Untap(target()),
            goad(target()),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::Stop, Join::And])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Creature)),
        ])])
    .card();
