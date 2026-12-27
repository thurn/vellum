// Generated from the card store by `just card header`: notes go below the end marker.
//! Goatnapper {2}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! When this creature enters, untap target Goat and gain control of it until end of turn. It gains
//! haste until end of turn.
// End of the generated card header.
// Provisional (unread 80ec14fece76, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Goatnapper
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Goat),
        ))
        .effect(&sequence(&[
            Effect::Untap(target()),
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
