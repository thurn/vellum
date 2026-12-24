// Generated from the card store by `just card header`: notes go below the end marker.
//! Gustrider Exuberant {2}{W}
//! Creature — Human Wizard, 1/2
//!
//! Flying
//! Sacrifice this creature: Creatures you control with power 5 or greater gain flying until end of
//! turn.
// End of the generated card header.
// Provisional (unread 68c5ffe251e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GustriderExuberant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                power_at_least(5),
            ])),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
