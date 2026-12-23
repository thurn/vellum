// Generated from the card store by `just card header`: notes go below the end marker.
//! Finch Formation {2}{U}
//! Creature — Bird Scout, 2/2
//!
//! Offspring {3} (You may pay an additional {3} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Flying
//! When this creature enters, target creature you control gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinchFormation
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::offspring(),
        when_enters(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))
        .target(&TargetSpec::permanent(creature_you_control())),
    ])
    .casting(&[CastingOption::Offspring(ManaCost::generic(3))])
    .excepts(&[CopyException::ONE_ONE])
    .card();
