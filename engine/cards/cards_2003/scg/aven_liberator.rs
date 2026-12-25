// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Liberator {2}{W}{W}
//! Creature — Bird Soldier, 2/3
//!
//! Flying
//! Morph {3}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature you control gains protection from the
//! color of your choice until end of turn.
// End of the generated card header.
// Provisional (unread bb5b817ba659, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenLiberator
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{3}{W}")))])
    .card();
