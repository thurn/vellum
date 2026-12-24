// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Dragon {5}{B}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! Acid Breath — When this creature enters, target creature an opponent controls gets -3/-3 until
//! end of turn.
// End of the generated card header.
// Phase draft 6d2e3e237aab: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlackDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Acid Breath")])
    .card();
