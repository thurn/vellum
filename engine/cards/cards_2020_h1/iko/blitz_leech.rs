// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitz Leech {5}{B}
//! Creature — Leech, 5/2
//!
//! Flash
//! When this creature enters, target creature an opponent controls gets -2/-2 until end of turn.
//! Remove all counters from that creature.
// End of the generated card header.
// Provisional (unread d8b13f88ea83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlitzLeech
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            remove_all_counters(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
