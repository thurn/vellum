// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistfire Weaver {3}{U}
//! Creature — Djinn Wizard, 3/1
//!
//! Flying
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature you control gains hexproof until end of
//! turn.
// End of the generated card header.
// Provisional (unread fffd0e983883, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistfireWeaver
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
