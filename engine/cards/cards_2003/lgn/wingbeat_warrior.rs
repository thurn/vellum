// Generated from the card store by `just card header`: notes go below the end marker.
//! Wingbeat Warrior {2}{W}
//! Creature — Bird Soldier Warrior, 2/1
//!
//! Flying
//! Morph {2}{W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
//! When this creature is turned face up, target creature gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread 689d916145c3, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingbeatWarrior
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::TURNED_FACE_UP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        ))])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{W}")))])
    .card();
